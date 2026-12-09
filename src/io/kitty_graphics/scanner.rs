use super::{GraphicsError, MAX_BODY};

const ESC: u8 = 0x1b;

pub(super) enum Event {
    Command(Vec<u8>),
    Rejected(GraphicsError),
}

#[derive(Default)]
enum State {
    #[default]
    Ground,
    Escape,
    Intro,
    Body,
    BodyEscape,
    Discard,
    DiscardEscape,
}

#[derive(Default)]
pub(super) struct Scanner {
    state: State,
    body: Vec<u8>,
}

impl Scanner {
    pub(super) fn advance(&mut self, byte: u8) -> Option<Event> {
        self.state = match (&self.state, byte) {
            (State::Escape | State::BodyEscape | State::DiscardEscape, b'_') => {
                if matches!(self.state, State::BodyEscape) {
                    return self.reject(State::Intro, GraphicsError::Interrupted);
                }
                State::Intro
            }
            (State::Intro, b'G') => State::Body,
            (State::BodyEscape, b'\\') => {
                self.state = State::Ground;
                return Some(Event::Command(std::mem::take(&mut self.body)));
            }
            (State::Body | State::BodyEscape, 0x18 | 0x1a) => {
                return self.reject(State::Ground, GraphicsError::Interrupted);
            }
            (State::Body, ESC) => State::BodyEscape,
            (State::Body, _) => return self.push(byte),
            (State::BodyEscape, ESC) => State::BodyEscape,
            (State::BodyEscape, _) => {
                return self.reject(State::Ground, GraphicsError::Interrupted);
            }
            (State::Intro | State::Discard | State::DiscardEscape, ESC) => State::DiscardEscape,
            (State::DiscardEscape, b'\\') | (State::Discard, 0x18 | 0x1a) => State::Ground,
            (State::Intro | State::Discard, _) => State::Discard,
            (_, ESC) => State::Escape,
            _ => State::Ground,
        };
        None
    }

    fn push(&mut self, byte: u8) -> Option<Event> {
        if self.body.len() == MAX_BODY {
            return self.reject(State::Discard, GraphicsError::ChunkTooLarge);
        }
        self.body.push(byte);
        None
    }

    fn reject(&mut self, state: State, error: GraphicsError) -> Option<Event> {
        self.state = state;
        self.body.clear();
        Some(Event::Rejected(error))
    }
}
