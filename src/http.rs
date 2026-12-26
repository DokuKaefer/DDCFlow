//! Synchronous WinHTTP handles, used exclusively by background workers.
use monitor_core::updates::{Failure, MAX_RESPONSE, Release, parse_response};
use std::{
    ffi::c_void,
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::Win32::Networking::WinHttp::*;

pub struct Handle(pub *mut c_void);
impl Handle {
    /// # Safety
    /// The pointer must be null or a newly owned WinHTTP handle.
    pub unsafe fn take(p: *mut c_void) -> Option<Self> {
        if p.is_null() { None } else { Some(Self(p)) }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: each handle was received on success and has one owning wrapper.
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}

impl Handle {
    fn option(&self, key: u32, value: u32) -> Result<(), Failure> {
        // SAFETY: the live session/request copies a DWORD synchronously.
        success(unsafe { WinHttpSetOption(self.0, key, (&value as *const u32).cast(), 4) })
    }
}

fn success(value: i32) -> Result<(), Failure> {
    (value != 0).then_some(()).ok_or(Failure::Connection)
}

const AGENT: &str = "DDCFlow";
const HOST: &str = "api.github.com";
const PATH: &str = "/repos/DokuKaefer/DDCFlow/releases/latest";
const HEADERS: &str = "Accept: application/vnd.github+json\r\n";
const DISABLED: u32 =
    WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION | WINHTTP_DISABLE_REDIRECTS;
const DEADLINE: Duration = Duration::from_secs(20);

fn session() -> Result<Handle, Failure> {
    // SAFETY: the session is synchronous and uses no proxy or callbacks.
    unsafe {
        let session = Handle::take(WinHttpOpen(
            crate::wide(AGENT).as_ptr(),
            WINHTTP_ACCESS_TYPE_NO_PROXY,
            null(),
            null(),
            0,
        ))
        .ok_or(Failure::Connection)?;
        success(WinHttpSetTimeouts(session.0, 4000, 5000, 4000, 5000))?;
        session.option(WINHTTP_OPTION_CONNECT_RETRIES, 1)?;
        session.option(
            WINHTTP_OPTION_SECURE_PROTOCOLS,
            WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2,
        )?;
        Ok(session)
    }
}

fn configure(request: &Handle) -> Result<(), Failure> {
    request.option(WINHTTP_OPTION_DISABLE_FEATURE, DISABLED)?;
    request.option(WINHTTP_OPTION_MAX_RESPONSE_HEADER_SIZE, 32 * 1024)?;
    request.option(WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT, 6000)?;
    Ok(())
}

// No caller-supplied URL, headers, credentials, query string or request body.
// Keep WinHTTP's certificate and hostname validation intact.
pub fn latest() -> Result<Release, Failure> {
    use crate::wide;
    let start = Instant::now();
    // SAFETY: all strings are NUL-terminated for the synchronous calls.
    // The request is dropped before its parent handles. No callbacks are used.
    unsafe {
        let session = session()?;
        let connection = Handle::take(WinHttpConnect(session.0, wide(HOST).as_ptr(), 443, 0))
            .ok_or(Failure::Connection)?;
        let request = Handle::take(WinHttpOpenRequest(
            connection.0,
            windows_sys::w!("GET"),
            wide(PATH).as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))
        .ok_or(Failure::Connection)?;
        configure(&request)?;
        success(WinHttpSendRequest(
            request.0,
            wide(HEADERS).as_ptr(),
            u32::MAX,
            null(),
            0,
            0,
            0,
        ))?;
        success(WinHttpReceiveResponse(request.0, null_mut()))?;
        let mut status = 0u32;
        let mut size = 4;
        success(WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&mut status as *mut u32).cast(),
            &mut size,
            null_mut(),
        ))?;
        read_release(status, start, |buffer| {
            let mut used = 0;
            success(WinHttpReadData(
                request.0,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut used,
            ))?;
            Ok(used as usize)
        })
    }
}

fn read_release(
    status: u32,
    start: Instant,
    mut read: impl FnMut(&mut [u8]) -> Result<usize, Failure>,
) -> Result<Release, Failure> {
    let mut body = Vec::new();
    let mut buffer = [0; 8192];
    if status == 200 {
        loop {
            if start.elapsed() >= DEADLINE {
                return Err(Failure::Connection);
            }
            let limit = buffer.len().min(MAX_RESPONSE + 1 - body.len());
            let n = read(&mut buffer[..limit])?;
            if n == 0 {
                break;
            }
            if n > limit || body.len() + n > MAX_RESPONSE {
                return Err(Failure::Invalid);
            }
            body.extend_from_slice(&buffer[..n]);
        }
    }
    parse_response(status, &body)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_anonymous_request_and_no_redirects() {
        assert_eq!(
            (AGENT, HOST, PATH),
            (
                "DDCFlow",
                "api.github.com",
                "/repos/DokuKaefer/DDCFlow/releases/latest"
            )
        );
        assert_eq!(HEADERS, "Accept: application/vnd.github+json\r\n");
        for feature in [
            WINHTTP_DISABLE_AUTHENTICATION,
            WINHTTP_DISABLE_COOKIES,
            WINHTTP_DISABLE_REDIRECTS,
        ] {
            assert_ne!(DISABLED & feature, 0);
        }
        let never = |_: &mut [u8]| panic!("unexpected body");
        assert_eq!(
            read_release(302, Instant::now(), never),
            Err(Failure::Invalid)
        );
        assert_eq!(read_release(429, Instant::now(), never), Err(Failure::Busy));
        assert_eq!(
            read_release(200, Instant::now() - DEADLINE, never),
            Err(Failure::Connection)
        );
    }
    #[test]
    fn winhttp_accepts_the_options_without_sending_a_request() {
        // SAFETY: create local handles only. No WinHttpSendRequest call.
        unsafe {
            let session = session().unwrap();
            let connection = Handle::take(WinHttpConnect(
                session.0,
                windows_sys::w!("127.0.0.1"),
                443,
                0,
            ))
            .unwrap();
            let request = Handle::take(WinHttpOpenRequest(
                connection.0,
                windows_sys::w!("GET"),
                windows_sys::w!("/"),
                null(),
                null(),
                null(),
                WINHTTP_FLAG_SECURE,
            ))
            .unwrap();
            configure(&request).unwrap();
        }
    }

    #[test]
    fn bounded_stream_even_without_content_length() {
        let mut count = 0;
        assert_eq!(
            read_release(200, Instant::now(), |b| {
                count += b.len();
                Ok(b.len())
            }),
            Err(Failure::Invalid)
        );
        assert_eq!(count, MAX_RESPONSE + 1);
        assert_eq!(
            read_release(200, Instant::now(), |_| Err(Failure::Connection)),
            Err(Failure::Connection)
        );
        let mut data = br#"{"tag_name":"v9.0.1","draft":false,"prerelease":false}"#.chunks(3);
        assert_eq!(
            read_release(200, Instant::now(), |buf| {
                let next = data.next().unwrap_or_default();
                buf[..next.len()].copy_from_slice(next);
                Ok(next.len())
            })
            .unwrap()
            .version
            .to_string(),
            "9.0.1"
        );
    }
}
