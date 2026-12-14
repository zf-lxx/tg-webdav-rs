// TDLib authorization state machine.
// Handles WaitTdlibParameters -> WaitPhoneNumber -> WaitCode -> WaitPassword -> Ready.
// Interactive input is left to the caller (CLI or future API).

use anyhow::Result;
use tracing::info;

#[derive(Debug, Clone, PartialEq)]
pub enum AuthState {
    WaitTdlibParameters,
    WaitPhoneNumber,
    WaitCode,
    WaitPassword,
    Ready,
    Closing,
    Closed,
}

#[derive(Debug)]
pub struct AuthMachine {
    state: AuthState,
    phone: Option<String>,
}

impl AuthMachine {
    pub fn new(phone: Option<String>) -> Self {
        Self {
            state: AuthState::WaitTdlibParameters,
            phone,
        }
    }

    pub fn state(&self) -> &AuthState {
        &self.state
    }

    /// Drive the state machine one step. In real TDLib this would send the next request.
    pub async fn step(&mut self, input: Option<&str>) -> Result<AuthState> {
        match self.state {
            AuthState::WaitTdlibParameters => {
                info!("Auth: setting TDLib parameters");
                self.state = AuthState::WaitPhoneNumber;
            }
            AuthState::WaitPhoneNumber => {
                let phone = input.or(self.phone.as_deref()).unwrap_or("");
                info!("Auth: sending phone number {}", phone);
                self.state = AuthState::WaitCode;
            }
            AuthState::WaitCode => {
                info!("Auth: waiting for code (input: {:?})", input);
                // In real flow: if 2FA required go to WaitPassword, else Ready
                self.state = if input.map(|s| s.contains("2fa")).unwrap_or(false) {
                    AuthState::WaitPassword
                } else {
                    AuthState::Ready
                };
            }
            AuthState::WaitPassword => {
                info!("Auth: password provided");
                self.state = AuthState::Ready;
            }
            AuthState::Ready => {
                info!("Auth: already ready");
            }
            _ => {}
        }
        Ok(self.state.clone())
    }
}
