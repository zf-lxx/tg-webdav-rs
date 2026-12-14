//! WebDAV server with multi-account, filters, range cache, and optional basic auth.

use std::io::SeekFrom;
use std::sync::Arc;
use std::time::SystemTime;

use anyhow::Result;
use bytes::Bytes;
use dav_server::{
    davpath::DavPath,
    fs::{
        DavDirEntry, DavFile, DavFileSystem, DavMetaData, FsError, FsFuture, FsResult, FsStream,
        OpenOptions, ReadDirMeta,
    },
    DavHandler,
};
use futures::future::ready;
use futures::stream::self;
use http::{header, Request, StatusCode};
use hyper::body::Incoming;
use hyper::service::service_fn;
use hyper_util::rt::{TokioExecutor, TokioIo};
use tokio::net::TcpListener;
use tracing::info;

use crate::cache::RangeCache;
use crate::config::Auth;
use crate::telegram::{AccountManager, TelegramClient};
use crate::vfs::VirtualFs;

#[derive(Clone)]
pub struct TelegramFs {
    vfs: VirtualFs,
    manager: AccountManager,
    cache: Arc<RangeCache>,
}

impl TelegramFs {
    pub fn new(vfs: VirtualFs, manager: AccountManager, cache: Arc<RangeCache>) -> Self {
        Self { vfs, manager, cache }
    }
}

#[derive(Debug, Clone)]
struct TelegramMeta {
    is_dir: bool,
    len: u64,
}

impl DavMetaData for TelegramMeta {
    fn len(&self) -> u64 { self.len }
    fn modified(&self) -> FsResult<SystemTime> { Ok(SystemTime::now()) }
    fn is_dir(&self) -> bool { self.is_dir }
    fn is_file(&self) -> bool { !self.is_dir }
    fn is_symlink(&self) -> bool { false }
    fn executable(&self) -> FsResult<bool> { Ok(false) }
    fn created(&self) -> FsResult<SystemTime> { Ok(SystemTime::now()) }
    fn accessed(&self) -> FsResult<SystemTime> { Ok(SystemTime::now()) }
    fn status_changed(&self) -> FsResult<SystemTime> { Ok(SystemTime::now()) }
}

#[derive(Debug)]
struct TelegramFile {
    file_id: i32,
    size: u64,
    pos: u64,
    account: String,
    client: Arc<TelegramClient>,
    cache: Arc<RangeCache>,
}

impl DavFile for TelegramFile {
    fn metadata(&mut self) -> FsFuture<'_, Box<dyn DavMetaData>> {
        let meta = TelegramMeta { is_dir: false, len: self.size };
        Box::pin(ready(Ok(Box::new(meta) as Box<dyn DavMetaData>)))
    }

    fn read_bytes(&mut self, count: usize) -> FsFuture<'_, Bytes> {
        let client = self.client.clone();
        let cache = self.cache.clone();
        let file_id = self.file_id;
        let offset = self.pos;
        let limit = count as u64;
        let account = self.account.clone();
        self.pos += limit;
        Box::pin(async move {
            if let Some(hit) = cache.get(&account, file_id, offset, limit) {
                return Ok(hit);
            }
            let data = client.download_range(file_id, offset, limit).await
                .map_err(|_| FsError::GeneralFailure)?;
            cache.put(&account, file_id, offset, limit, data.clone());
            Ok(data)
        })
    }

    fn seek(&mut self, pos: SeekFrom) -> FsFuture<'_, u64> {
        match pos {
            SeekFrom::Start(p) => self.pos = p,
            SeekFrom::Current(p) => self.pos = (self.pos as i64 + p) as u64,
            SeekFrom::End(p) => self.pos = (self.size as i64 + p) as u64,
        }
        let p = self.pos;
        Box::pin(ready(Ok(p)))
    }

    fn write_buf(&mut self, _buf: Box<dyn bytes::Buf + Send>) -> FsFuture<'_, ()> {
        Box::pin(ready(Err(FsError::NotImplemented)))
    }
    fn write_bytes(&mut self, _buf: Bytes) -> FsFuture<'_, ()> {
        Box::pin(ready(Err(FsError::NotImplemented)))
    }
    fn flush(&mut self) -> FsFuture<'_, ()> {
        Box::pin(ready(Ok(())))
    }
}

#[derive(Debug)]
struct TelegramDirEntry {
    name: String,
    is_dir: bool,
    size: u64,
}

impl DavDirEntry for TelegramDirEntry {
    fn name(&self) -> Vec<u8> { self.name.as_bytes().to_vec() }
    fn metadata(&self) -> FsFuture<'_, Box<dyn DavMetaData>> {
        let meta = TelegramMeta { is_dir: self.is_dir, len: self.size };
        Box::pin(ready(Ok(Box::new(meta) as Box<dyn DavMetaData>)))
    }
}

impl DavFileSystem for TelegramFs {
    fn open<'a>(&'a self, path: &'a DavPath, _options: OpenOptions) -> FsFuture<'a, Box<dyn DavFile>> {
        let vfs = self.vfs.clone();
        let manager = self.manager.clone();
        let cache = self.cache.clone();
        let path_str = path.as_rel_ospath().to_string_lossy().to_string();
        Box::pin(async move {
            match vfs.resolve(std::path::Path::new(&path_str)).await {
                Ok(Some((false, size, Some((account, file_id))))) => {
                    let client = manager.get(&account)
                        .or_else(|| manager.default())
                        .ok_or(FsError::GeneralFailure)?;
                    let file = TelegramFile {
                        file_id,
                        size,
                        pos: 0,
                        account,
                        client,
                        cache,
                    };
                    Ok(Box::new(file) as Box<dyn DavFile>)
                }
                _ => Err(FsError::NotFound),
            }
        })
    }

    fn read_dir<'a>(&'a self, path: &'a DavPath, _meta: ReadDirMeta) -> FsFuture<'a, FsStream<Box<dyn DavDirEntry>>> {
        let vfs = self.vfs.clone();
        let path_str = path.as_rel_ospath().to_string_lossy().to_string();
        Box::pin(async move {
            let entries = vfs.list(std::path::Path::new(&path_str)).await
                .map_err(|_| FsError::GeneralFailure)?;
            let stream = stream::iter(entries.into_iter().map(|(name, is_dir, size)| {
                Ok(Box::new(TelegramDirEntry { name, is_dir, size }) as Box<dyn DavDirEntry>)
            }));
            Ok(Box::pin(stream) as FsStream<Box<dyn DavDirEntry>>)
        })
    }

    fn metadata<'a>(&'a self, path: &'a DavPath) -> FsFuture<'a, Box<dyn DavMetaData>> {
        let vfs = self.vfs.clone();
        let path_str = path.as_rel_ospath().to_string_lossy().to_string();
        Box::pin(async move {
            match vfs.resolve(std::path::Path::new(&path_str)).await {
                Ok(Some((is_dir, size, _))) => {
                    Ok(Box::new(TelegramMeta { is_dir, len: size }) as Box<dyn DavMetaData>)
                }
                _ => Err(FsError::NotFound),
            }
        })
    }
}

fn check_auth(req: &Request<Incoming>, auth: &Option<Auth>) -> bool {
    let Some(auth) = auth else { return true; };
    if let Some(hv) = req.headers().get(header::AUTHORIZATION) {
        if let Ok(s) = hv.to_str() {
            if let Some(b64) = s.strip_prefix("Basic ") {
                if let Ok(decoded) = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, b64) {
                    if let Ok(pair) = String::from_utf8(decoded) {
                        let mut sp = pair.splitn(2, ':');
                        if sp.next() == Some(&auth.username) && sp.next() == Some(&auth.password) {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

pub async fn start_server(
    listen: &str,
    manager: AccountManager,
    vfs: VirtualFs,
    cache: Arc<RangeCache>,
    auth: Option<Auth>,
) -> Result<()> {
    let fs = TelegramFs::new(vfs, manager, cache);
    let dav = DavHandler::builder()
        .filesystem(Box::new(fs))
        .build_handler();

    let addr: std::net::SocketAddr = listen.parse()?;
    let listener = TcpListener::bind(addr).await?;
    info!("WebDAV server listening on {} - multi-account + filters + cache + auth ready", listen);

    loop {
        let (stream, _) = listener.accept().await?;
        let dav = dav.clone();
        let auth = auth.clone();
        tokio::spawn(async move {
            let io = TokioIo::new(stream);
            let service = service_fn(move |req: Request<Incoming>| {
                let dav = dav.clone();
                let auth = auth.clone();
                async move {
                    // Health endpoint
                    if req.uri().path() == "/health" {
                        let resp = http::Response::builder()
                            .status(StatusCode::OK)
                            .body(http_body_util::Full::new(Bytes::from("ok")))
                            .unwrap();
                        return Ok::<_, std::convert::Infallible>(resp);
                    }
                    if !check_auth(&req, &auth) {
                        let resp = http::Response::builder()
                            .status(StatusCode::UNAUTHORIZED)
                            .header(header::WWW_AUTHENTICATE, "Basic realm=\"tg-webdav\"")
                            .body(http_body_util::Full::new(Bytes::from("auth required")))
                            .unwrap();
                        return Ok(resp);
                    }
                    Ok(dav.handle(req).await)
                }
            });
            if let Err(e) = hyper_util::server::conn::auto::Builder::new(TokioExecutor::new())
                .serve_connection(io, service)
                .await
            {
                tracing::error!("connection error: {:?}", e);
            }
        });
    }
}
