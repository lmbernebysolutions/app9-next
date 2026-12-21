//! Local acoustic stop cue: three short, loud claps separated by quiet.
//! Verbal commands still use the recognizer. This detector can only signal stop.
use super::{Input, ModelError, Output, Pcm, SpeechEvent};
use futures::{StreamExt, stream};
use tokio::sync::mpsc;

#[derive(Default)]
struct Detector {
    samples: usize,
    energy: u64,
    loud: usize,
    quiet: usize,
    claps: u8,
}

impl Detector {
    fn push(&mut self, pcm: &[i16]) -> bool {
        let mut stop = false;
        for &sample in pcm {
            self.energy += i64::from(sample).pow(2) as u64;
            self.samples += 1;
            if self.samples == 160 {
                // 10 ms windows independent of microphone packet boundaries.
                let power = self.energy / 160;
                self.samples = 0;
                self.energy = 0;
                if power >= 6000 * 6000 {
                    if self.loud == 0 && !(8..=45).contains(&self.quiet) {
                        self.claps = 0;
                    }
                    self.quiet = 0;
                    self.loud += 1;
                } else if power <= 500 * 500 {
                    self.quiet += 1;
                    if self.quiet == 1 {
                        if (1..=6).contains(&self.loud) {
                            self.claps += 1;
                            if self.claps == 3 {
                                stop = true;
                                self.claps = 0;
                            }
                        } else {
                            self.claps = 0;
                        }
                        self.loud = 0;
                    }
                } else {
                    self.loud = 0;
                    self.claps = 0;
                    self.quiet = 0;
                }
            }
        }
        stop
    }
}

/// Keep reading raw capture while the recognizer waits for a response.
/// A full audio queue must never splice unrelated speech into a command.
pub(super) fn monitor(
    mut pcm: Input<Pcm>,
    open: impl FnOnce(Input<Pcm>) -> Output<SpeechEvent>,
) -> Output<SpeechEvent> {
    let (audio, mut frames) = mpsc::channel(1);
    let (urgent, mut cues) = mpsc::channel(1);
    let stop = crate::models::SPEECH_STOP
        .try_with(Clone::clone)
        .unwrap_or_else(|_| urgent.clone());
    let mut events = open(stream::poll_fn(move |cx| frames.poll_recv(cx)).boxed());
    tokio::spawn(async move {
        let mut detector = Detector::default();
        let mut pending = Vec::new();
        loop {
            tokio::select! {
                biased;
                _ = audio.closed() => return,
                Ok(permit) = audio.reserve(), if !pending.is_empty() => {
                    permit.send(std::mem::take(&mut pending));
                }
                next = pcm.next() => {
                    let Some(frame) = next else {
                        if !pending.is_empty() { let _ = audio.send(pending).await; }
                        return;
                    };
                    if detector.push(&frame) {
                        let _ = stop.try_send(Ok(SpeechEvent::EmergencyStop));
                    }
                    // Coalesce bursts by sample count. Packet sizes vary by device.
                    if pending.is_empty() {
                        pending = frame;
                    } else if pending.len() + frame.len() <= super::openai::MAX_SAMPLES {
                        pending.extend(frame);
                    } else {
                        let _ = urgent.try_send(Err(ModelError::Unavailable("Microphone queue full".into())));
                        return;
                    }
                    tokio::task::consume_budget().await;
                }
            }
        }
    });
    stream::poll_fn(move |cx| {
        if let std::task::Poll::Ready(Some(cue)) = cues.poll_recv(cx) {
            return std::task::Poll::Ready(Some(cue));
        }
        events.poll_next_unpin(cx)
    })
    .boxed()
}
