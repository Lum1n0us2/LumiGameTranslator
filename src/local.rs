//! Plan and run one local document without blocking either platform's IPC queue.
mod native;
use crate::{prefix, Request, Result};
use serde_json::{json, Value};
use std::{
    collections::VecDeque,
    ops::Range,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
        Arc, Mutex,
    },
    thread,
};
use unicode_segmentation::UnicodeSegmentation;

const INFERENCE: &str = "로컬 번역에 실패했습니다. 여유 메모리를 확인하세요.";
const STOPPED: &str = "번역을 중단했습니다.";
const GUIDE: &str = "번역 지침이 너무 길어 원문을 처리할 수 없습니다. 설정에서 지침을 줄이세요.";
const LIMIT: &str = "더 나눌 수 없는 구간입니다. 번역 지침을 줄이거나 해당 원문을 확인하세요.";

trait Engine {
    fn context(&self) -> usize;
    fn count(&mut self, prompt: &str) -> Result<usize>;
    // None means the generation exhausted its output budget.
    fn generate(&mut self, prompt: &str) -> Result<Option<String>>;
}

// Prefer a sentence end, then a word boundary, then a complete grapheme.
// Avoid tiny first pieces when splitting a very long sentence.
fn boundary(text: &str, ends: &[usize]) -> usize {
    let mut space = None;
    for &i in ends[ends.len() / 2..].iter().rev() {
        let left = &text[..i];
        let right = &text[i..];
        if left.ends_with(['。', '！', '？', '!', '?', '…'])
            || (left.ends_with('.') && right.starts_with(char::is_whitespace))
        {
            return i;
        }
        if space.is_none() && right.starts_with(char::is_whitespace) {
            space = Some(i);
        }
    }
    space.unwrap_or(ends[ends.len() - 1])
}

// Work with byte ranges into the original document. Gaps contain exactly the
// user's separators, including indentation, blank lines and CRLF.
fn plan(
    engine: &mut impl Engine,
    prefix: &str,
    text: &str,
    stop: &AtomicBool,
) -> Result<VecDeque<Range<usize>>> {
    let base = engine.count(prefix)?;
    let context = engine.context();
    let ceiling = context - context / 4;
    if base >= ceiling {
        return Err(GUIDE);
    }
    // Leave approximately two output tokens per token of source. Count the
    // entire templated request, since token counts aren't additive.
    let budget = ceiling.min(base + (context - base) / 3);
    let mut queue = VecDeque::new();
    let mut offset = 0;
    for line in text.split_inclusive(['\n', '\r', '\u{2028}', '\u{2029}']) {
        let mut start = offset + line.len() - line.trim_start().len();
        let end = offset + line.trim_end().len();
        offset += line.len();
        while start < end {
            if stop.load(Relaxed) {
                return Err(STOPPED);
            }
            let tail = &text[start..end];
            // Bound the tokenizer input even for a huge unbroken line.
            let ends: Vec<_> = tail
                .grapheme_indices(true)
                .take(context)
                .map(|(i, g)| i + g.len())
                .collect();
            let fits = |engine: &mut _, n: usize| -> Result<bool> {
                let prompt = format!("{prefix}{}", &tail[..ends[n - 1]]);
                Ok(Engine::count(engine, &prompt)? <= budget)
            };
            let mut high = ends.len();
            let mut low = 0;
            if fits(engine, high)? {
                low = high;
            } else {
                while low + 1 < high {
                    let mid = (low + high) / 2;
                    if fits(engine, mid)? {
                        low = mid;
                    } else {
                        high = mid;
                    }
                }
            }
            if low == 0 {
                return Err(if base > context / 2 { GUIDE } else { LIMIT });
            }
            let size = if ends[low - 1] == tail.len() {
                tail.len()
            } else {
                boundary(tail, &ends[..low])
            };
            let part = tail[..size].trim_end();
            queue.push_back(start..start + part.len());
            start += size;
            let rest = &text[start..end];
            start += rest.len() - rest.trim_start().len();
        }
    }
    Ok(queue)
}

fn bisect(text: &str, range: Range<usize>) -> Result<[Range<usize>; 2]> {
    let s = &text[range.clone()];
    let ends: Vec<_> = s.grapheme_indices(true).skip(1).map(|(i, _)| i).collect();
    if ends.is_empty() {
        return Err(LIMIT);
    }
    let cut = boundary(s, &ends[..ends.len().div_ceil(2)]);
    let left = range.start + s[..cut].trim_end().len();
    let right = range.end - s[cut..].trim_start().len();
    if left == range.start || right == range.end {
        return Err(LIMIT);
    }
    Ok([range.start..left, right..range.end])
}

#[derive(Default)]
struct Progress {
    done: usize,
    total: usize,
    percent: usize,
    delta: String,
    finished: bool,
    error: Option<&'static str>,
}

fn translate(
    engine: &mut impl Engine,
    prefix: &str,
    text: &str,
    stop: &AtomicBool,
    state: &Mutex<Progress>,
) -> Result<()> {
    let mut queue = plan(engine, prefix, text, stop)?;
    let mut last = 0;
    state.lock().unwrap().total = queue.len();
    while let Some(range) = queue.pop_front() {
        if stop.load(Relaxed) {
            return Err(STOPPED);
        }
        let prompt = format!("{prefix}{}", &text[range.clone()]);
        let result = engine.generate(&prompt)?;
        if stop.load(Relaxed) {
            return Err(STOPPED);
        }
        let Some(output) = result else {
            let [first, second] = bisect(text, range)?;
            queue.push_front(second);
            queue.push_front(first);
            state.lock().unwrap().total += 1;
            continue;
        };
        let mut progress = state.lock().unwrap();
        progress.delta.push_str(&text[last..range.start]);
        progress.delta.push_str(&output);
        last = range.end;
        if queue.is_empty() {
            progress.delta.push_str(&text[last..]);
            last = text.len();
        }
        progress.done += 1;
        // Source coverage remains monotonic when the plan grows on retry.
        progress.percent = (last as u64 * 100 / text.len() as u64) as usize;
    }
    Ok(())
}

fn run(r: &Request, stop: &AtomicBool, state: &Mutex<Progress>) -> Result<()> {
    let prefix = prefix(r)?;
    if stop.load(Relaxed) {
        return Err(STOPPED);
    }
    let mut engine = native::Session::open(r, stop)?;
    translate(&mut engine, &prefix, &r.text, stop, state)
}

pub(super) fn blocking(r: &Request) -> Result<String> {
    let state = Mutex::new(Progress::default());
    run(r, &AtomicBool::new(false), &state)?;
    Ok(state.into_inner().unwrap().delta)
}

#[derive(Default)]
struct Job {
    id: u64,
    stop: AtomicBool,
    state: Mutex<Progress>,
}

static CURRENT: Mutex<Option<Arc<Job>>> = Mutex::new(None);
static NEXT: AtomicU64 = AtomicU64::new(1);

pub(super) fn start(r: Request) -> Result<Value> {
    let mut current = CURRENT.lock().unwrap();
    if current
        .as_ref()
        .is_some_and(|j| !j.state.lock().unwrap().finished)
    {
        return Err("이전 번역을 종료하고 있습니다. 잠시 후 다시 시도하세요.");
    }
    let id = NEXT.fetch_add(1, Relaxed);
    let job = Arc::new(Job {
        id,
        ..Job::default()
    });
    let worker = job.clone();
    thread::Builder::new()
        .name("lumitrans-local".into())
        .spawn(move || {
            let result = std::panic::catch_unwind(|| run(&r, &worker.stop, &worker.state))
                .unwrap_or(Err(INFERENCE));
            let mut progress = worker.state.lock().unwrap();
            progress.error = result.err();
            progress.finished = true;
        })
        .map_err(|_| INFERENCE)?;
    *current = Some(job);
    Ok(json!({"job":id}))
}

// Polling drains only new completed parts. A stop request never drains text,
// so concurrent polls cannot reorder or discard an already translated part.
pub fn control(id: u64, cancel: bool) -> Value {
    let mut current = CURRENT.lock().unwrap();
    let Some(job) = current.as_ref().filter(|j| j.id == id) else {
        return json!({"error":"진행 중인 번역이 없습니다."});
    };
    let mut p = job.state.lock().unwrap();
    if cancel {
        if !p.finished && (p.total == 0 || p.done < p.total) {
            job.stop.store(true, Relaxed);
        }
        return json!({});
    }
    let stopped = job.stop.load(Relaxed);
    let result = json!({"done":p.done,"total":p.total,"percent":p.percent,
        "delta":std::mem::take(&mut p.delta),"finished":p.finished,
        "cancelled":stopped,"failure":if stopped {None} else {p.error}});
    if p.finished {
        drop(p);
        *current = None;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo<'a> {
        window: usize,
        output_limit: usize,
        calls: Vec<String>,
        stop_on_second: Option<&'a AtomicBool>,
    }

    impl Engine for Echo<'_> {
        fn context(&self) -> usize {
            self.window
        }
        fn count(&mut self, prompt: &str) -> Result<usize> {
            // Two template tokens plus one token per grapheme.
            Ok(2 + prompt.graphemes(true).count())
        }
        fn generate(&mut self, prompt: &str) -> Result<Option<String>> {
            assert!(self.count(prompt)? <= self.window * 3 / 4);
            let input = prompt.strip_prefix("guide:").unwrap();
            self.calls.push(input.to_string());
            if self.calls.len() == 2 {
                if let Some(stop) = self.stop_on_second {
                    stop.store(true, Relaxed);
                }
            }
            Ok((input.graphemes(true).count() <= self.output_limit).then(|| input.to_owned()))
        }
    }

    fn echo(window: usize, output_limit: usize) -> Echo<'static> {
        Echo {
            window,
            output_limit,
            calls: Vec::new(),
            stop_on_second: None,
        }
    }

    #[test]
    fn long_document_is_lossless_with_crlf_and_graphemes() {
        let text = format!(
            " \tHello.  Hi!\r\n\r\n  {}\t\n \n끝  ",
            "👩‍🔬e\u{301}𠮷".repeat(6000)
        );
        let mut model = echo(4096, usize::MAX);
        let state = Mutex::default();
        translate(&mut model, "guide:", &text, &AtomicBool::new(false), &state).unwrap();
        let p = state.into_inner().unwrap();
        assert_eq!(p.delta, text);
        assert!(p.total > 10 && p.done == p.total);
        assert_eq!(p.percent, 100);
        for call in model.calls.iter().filter(|s| s.contains('👩')) {
            assert!(call
                .graphemes(true)
                .all(|g| matches!(g, "👩‍🔬" | "e\u{301}" | "𠮷")));
        }
    }

    #[test]
    fn prefer_sentence_then_word_then_grapheme() {
        for (text, first) in [
            ("Hello. New words.", "Hello."),
            ("여기는 역입니다. 다음 문장", "여기는 역입니다."),
            ("次の駅です。到着します。", "次の駅です。"),
            ("First word before", "First word"),
            ("中文没有空格也没有标点符号", "中文没有空格也没有标"),
        ] {
            let mut model = echo(38, 100); // Ten source tokens per chunk.
            let state = Mutex::default();
            translate(&mut model, "guide:", text, &AtomicBool::new(false), &state).unwrap();
            assert_eq!(model.calls[0], first);
            assert_eq!(state.into_inner().unwrap().delta, text);
        }
    }

    #[test]
    fn retry_only_unfinished_part_without_duplication() {
        let mut model = echo(4096, 4);
        let state = Mutex::default();
        let text = "one\n  two three    four\n끝";
        translate(&mut model, "guide:", text, &AtomicBool::new(false), &state).unwrap();
        let p = state.into_inner().unwrap();
        assert_eq!(p.delta, text);
        assert!(p.done > 3 && p.done == p.total && p.percent == 100);
        assert_eq!(model.calls.iter().filter(|s| *s == "one").count(), 1);
    }

    #[test]
    fn impossible_limits_fail_without_looping() {
        let flag = AtomicBool::new(false);
        let state = Mutex::default();
        let mut model = echo(40, 0);
        assert_eq!(
            translate(&mut model, &"지".repeat(31), "hi", &flag, &state),
            Err(GUIDE)
        );
        assert!(model.calls.is_empty());
        assert_eq!(
            translate(&mut model, "guide:", "👩‍🔬", &flag, &state),
            Err(LIMIT)
        );
        assert_eq!(model.calls.len(), 1);
    }

    #[test]
    fn stop_keeps_only_committed_results() {
        let stop = AtomicBool::new(false);
        let mut model = echo(4096, 100);
        model.stop_on_second = Some(&stop);
        let state = Mutex::default();
        assert_eq!(
            translate(&mut model, "guide:", "one\ntwo\nthree", &stop, &state),
            Err(STOPPED)
        );
        let p = state.into_inner().unwrap();
        assert_eq!(p.delta, "one");
        assert_eq!((p.done, p.total), (1, 3));
        assert!(p.percent > 0 && p.percent < 100);
        assert_eq!(model.calls, ["one", "two"]);
    }

    #[test]
    fn job_control_is_scoped_and_drains_once() {
        let job = Arc::new(Job {
            id: 91,
            ..Job::default()
        });
        *CURRENT.lock().unwrap() = Some(job.clone());
        job.state.lock().unwrap().delta = "부분".into();
        assert!(control(92, true)["error"].is_string());
        assert!(!job.stop.load(Relaxed));
        control(91, true);
        assert!(job.stop.load(Relaxed));
        assert_eq!(control(91, false)["delta"], "부분");
        job.state.lock().unwrap().finished = true;
        let end = control(91, false);
        assert_eq!(end["delta"], "");
        assert_eq!(end["cancelled"], true);
        assert!(control(91, false)["error"].is_string());
    }
}
