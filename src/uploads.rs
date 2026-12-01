use std::io::{self, Cursor};
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use image::{ImageError, ImageFormat, ImageReader, Limits};
use laravel::http::{UploadedFile, client};
use laravel::prelude::{OrAbort, Params};
use laravel::storage::{self, FileResponse};
use laravel::stream::TryStreamExt;
use url::{Host, Url};
use uuid::Uuid;

use crate::models::Post;

const MAX_UPLOAD_BYTES: usize = 5 * 1024 * 1024;
const MAX_REDIRECTS: usize = 3;
const MAX_IMAGE_SIDE: u32 = 4096;
const MAX_DECODE_BYTES: u64 = 80 * 1024 * 1024;
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UploadError {
    InvalidImage,
    TooLarge,
    DownloadFailed,
}

impl UploadError {
    pub fn translation_key(self) -> &'static str {
        match self {
            Self::InvalidImage => "image_invalid",
            Self::TooLarge => "image_too_large",
            Self::DownloadFailed => "image_download_failed",
        }
    }
}

#[derive(Debug)]
pub struct ImageUpload {
    bytes: Vec<u8>,
    extension: &'static str,
}

impl ImageUpload {
    /// An uploaded file takes precedence over a URL, matching the original request.
    pub async fn prepare(local: Option<&[u8]>, remote: Option<&str>) -> Result<Option<Self>, UploadError> {
        let bytes = match local {
            Some(bytes) => {
                check_size(bytes.len() as u64)?;
                bytes.to_vec()
            }
            None => match remote.map(str::trim).filter(|url| !url.is_empty()) {
                Some(url) => download_image(url).await?,
                None => return Ok(None),
            },
        };

        Self::decode(bytes).await.map(Some)
    }

    pub async fn prepare_file(local: Option<&UploadedFile>, remote: Option<&str>) -> Result<Option<Self>, UploadError> {
        let Some(file) = local else {
            return Self::prepare(None, remote).await;
        };
        check_size(file.size())?;
        let bytes = file.bytes().await.map_err(|_| UploadError::InvalidImage)?;
        Self::decode(bytes).await.map(Some)
    }

    async fn decode(bytes: Vec<u8>) -> Result<Self, UploadError> {
        tokio::task::spawn_blocking(move || {
            let extension = image_extension(&bytes)?;
            Ok(Self { bytes, extension })
        })
        .await
        .map_err(|_| UploadError::InvalidImage)?
    }

    pub async fn store(self) -> laravel::Result<String> {
        let path = format!("posts/{}.{}", Uuid::new_v4(), self.extension);
        storage::disk("public")?.put(&path, self.bytes).await?;
        Ok(path)
    }
}

pub fn sanitize_content(content: &str) -> String {
    ammonia::clean(content)
}

/// Called after the database commits a replacement, or to discard a failed write's new upload.
pub async fn delete(path: &str) -> laravel::Result<()> {
    if path.strip_prefix("posts/").and_then(image_mime).is_some() {
        storage::disk("public")?.delete(path).await?;
    }
    Ok(())
}

pub async fn serve(Params(name): Params<String>) -> laravel::Result<FileResponse> {
    let mime = image_mime(&name).or_abort(404)?;
    let path = format!("posts/{name}");
    if !Post::query()
        .filter(Post::active())
        .filter(Post::image.eq(&path))
        .exists()
        .await?
    {
        laravel::abort!(404);
    }
    Ok(storage::disk("public")?.response(&path)?.content_type(mime))
}

fn image_mime(filename: &str) -> Option<&'static str> {
    let (id, extension) = filename.split_once('.')?;
    let uuid = Uuid::parse_str(id).ok()?;
    if uuid.get_version_num() != 4 || uuid.to_string() != id {
        return None;
    }
    match extension {
        "bmp" => Some("image/bmp"),
        "gif" => Some("image/gif"),
        "jpg" => Some("image/jpeg"),
        "png" => Some("image/png"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

fn check_size(size: u64) -> Result<(), UploadError> {
    if size > MAX_UPLOAD_BYTES as u64 {
        Err(UploadError::TooLarge)
    } else {
        Ok(())
    }
}

fn image_extension(bytes: &[u8]) -> Result<&'static str, UploadError> {
    check_size(bytes.len() as u64)?;
    let mut image = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| UploadError::InvalidImage)?;
    let extension = match image.format() {
        Some(ImageFormat::Bmp) => "bmp",
        Some(ImageFormat::Gif) => "gif",
        Some(ImageFormat::Jpeg) => "jpg",
        Some(ImageFormat::Png) => "png",
        Some(ImageFormat::WebP) => "webp",
        _ => return Err(UploadError::InvalidImage),
    };
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_SIDE);
    limits.max_image_height = Some(MAX_IMAGE_SIDE);
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    image.limits(limits);
    image.decode().map_err(|error| match error {
        ImageError::Limits(_) => UploadError::TooLarge,
        _ => UploadError::InvalidImage,
    })?;
    Ok(extension)
}

async fn download_image(input: &str) -> Result<Vec<u8>, UploadError> {
    let url = Url::parse(input).map_err(|_| UploadError::DownloadFailed)?;
    tokio::time::timeout(DOWNLOAD_TIMEOUT, download_with_redirects(url))
        .await
        .map_err(|_| UploadError::DownloadFailed)?
}

async fn download_with_redirects(mut url: Url) -> Result<Vec<u8>, UploadError> {
    use client::reqwest::redirect::Policy;

    for hop in 0..=MAX_REDIRECTS {
        let pinned_dns = destination(&url).await?;
        let response = client::get(url.to_string())
            .configure_transport(move |transport| {
                transport
                    .no_proxy()
                    .no_gzip()
                    .no_brotli()
                    .no_deflate()
                    .no_zstd()
                    .redirect(Policy::none())
                    .dns_resolver(pinned_dns.clone())
            })
            .stream()
            .await
            .map_err(|_| UploadError::DownloadFailed)?;

        if matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) && hop < MAX_REDIRECTS {
            let location = response.header("location").ok_or(UploadError::DownloadFailed)?;
            let next = url.join(location).map_err(|_| UploadError::DownloadFailed)?;
            if url.scheme() == "https" && next.scheme() != "https" {
                return Err(UploadError::DownloadFailed);
            }
            // The next loop resolves, validates and pins the new destination independently.
            url = next;
            continue;
        }

        if !response.successful() {
            return Err(UploadError::DownloadFailed);
        }
        if let Some(length) = response.header("content-length").and_then(|length| length.parse().ok()) {
            check_size(length)?;
        }

        let mut bytes = Vec::new();
        let mut chunks = response.chunks();
        while let Some(chunk) = chunks.try_next().await.map_err(|_| UploadError::DownloadFailed)? {
            check_size(bytes.len().saturating_add(chunk.len()) as u64)?;
            bytes.extend_from_slice(&chunk);
        }
        return Ok(bytes);
    }

    Err(UploadError::DownloadFailed)
}

/// The connector may use only addresses that passed validation for this request. In
/// particular it cannot issue a second DNS query when the first answer has changed.
#[derive(Clone, Debug)]
struct PinnedDns {
    host: String,
    addresses: Vec<SocketAddr>,
}

impl client::reqwest::dns::Resolve for PinnedDns {
    fn resolve(&self, name: client::reqwest::dns::Name) -> client::reqwest::dns::Resolving {
        let addresses = self
            .host
            .eq_ignore_ascii_case(name.as_str())
            .then(|| self.addresses.clone())
            .filter(|addresses| !addresses.is_empty());
        Box::pin(async move {
            let addresses = addresses.ok_or_else(|| io::Error::other("unverified DNS name"))?;
            let addresses: client::reqwest::dns::Addrs = Box::new(addresses.into_iter());
            Ok(addresses)
        })
    }
}

async fn destination(url: &Url) -> Result<PinnedDns, UploadError> {
    let port = match url.scheme() {
        "http" => 80,
        "https" => 443,
        _ => return Err(UploadError::DownloadFailed),
    };
    if url.port_or_known_default() != Some(port) || !url.username().is_empty() || url.password().is_some() {
        return Err(UploadError::DownloadFailed);
    }

    let (host, addresses) = match url.host().ok_or(UploadError::DownloadFailed)? {
        Host::Ipv4(ip) => (ip.to_string(), vec![SocketAddr::from((ip, port))]),
        Host::Ipv6(ip) => (ip.to_string(), vec![SocketAddr::from((ip, port))]),
        Host::Domain(host) => {
            let dns_name = host.trim_end_matches('.');
            if !dns_name.contains('.')
                || [".localhost", ".local", ".internal", ".home.arpa"]
                    .iter()
                    .any(|suffix| dns_name.ends_with(suffix))
            {
                return Err(UploadError::DownloadFailed);
            }

            // Absolute lookups avoid a machine's DNS search suffixes.
            let absolute_name = format!("{dns_name}.");
            let addresses = tokio::net::lookup_host((absolute_name, port))
                .await
                .map_err(|_| UploadError::DownloadFailed)?
                .collect();
            (host.to_owned(), addresses)
        }
    };
    if addresses.is_empty() || addresses.iter().any(|address| !public_ip(address.ip())) {
        return Err(UploadError::DownloadFailed);
    }
    Ok(PinnedDns { host, addresses })
}

fn public_ip(ip: IpAddr) -> bool {
    // Exclude all IANA special-purpose and multicast blocks. Azure WireServer also
    // uses a globally numbered virtual IP which is reachable only inside its network.
    match ip {
        IpAddr::V4(ip) => !matches!(
            ip.octets(),
            [0 | 10 | 127 | 224..=255, ..]
                | [100, 64..=127, ..]
                | [168, 63, 129, 16]
                | [169, 254, ..]
                | [172, 16..=31, ..]
                | [192, 0, 0 | 2, _]
                | [192, 31, 196, _]
                | [192, 52, 193, _]
                | [192, 88, 99, _]
                | [192, 168, ..]
                | [192, 175, 48, _]
                | [198, 18 | 19, ..]
                | [198, 51, 100, _]
                | [203, 0, 113, _]
        ),
        IpAddr::V6(ip) => {
            let [first, second, third, ..] = ip.segments();
            (0x2000..=0x3fff).contains(&first)
                && !matches!(
                    (first, second, third),
                    (0x2001, 0..=0x01ff | 0x0db8, _)
                        | (0x2002, ..)
                        | (0x2620, 0x004f, 0x8000)
                        | (0x3fff, 0..=0x0fff, _)
                )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_images_and_rejects_oversize_corrupt_or_active_files() {
        let mut png = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(2, 2)
            .write_to(&mut png, ImageFormat::Png)
            .unwrap();
        assert_eq!(image_extension(png.get_ref()), Ok("png"));
        assert_eq!(image_extension(&png.get_ref()[..12]), Err(UploadError::InvalidImage));
        assert_eq!(
            image_extension(b"<svg xmlns='http://www.w3.org/2000/svg'/>"),
            Err(UploadError::InvalidImage)
        );
        assert_eq!(check_size(MAX_UPLOAD_BYTES as u64), Ok(()));
        assert_eq!(check_size(MAX_UPLOAD_BYTES as u64 + 1), Err(UploadError::TooLarge));
    }

    #[test]
    fn storage_keys_accept_only_generated_filenames() {
        let id = Uuid::new_v4();
        assert_eq!(image_mime(&format!("{id}.png")), Some("image/png"));
        for invalid in [
            format!("{id}.svg"),
            format!("{id}.png.html"),
            format!("../{id}.png"),
            format!("%2F{id}.png"),
            "00000000-0000-0000-0000-000000000000.png".into(),
        ] {
            assert_eq!(image_mime(&invalid), None, "{invalid}");
        }
    }

    #[test]
    fn sanitization_preserves_rich_text_and_removes_active_markup() {
        let content = sanitize_content(
            "<div><strong>Hello</strong> <em>world</em></div><script>alert(1)</script>             <a href='javascript:alert(1)' onclick='alert(2)'>Unsafe link</a>",
        );
        assert!(content.contains("<strong>Hello</strong> <em>world</em>"));
        for removed in ["script", "onclick", "alert"] {
            assert!(!content.contains(removed), "{content}");
        }
    }

    #[test]
    fn permits_public_unicast_only() {
        for address in [
            "0.1.2.3",
            "10.1.2.3",
            "100.64.0.1",
            "127.0.0.1",
            "168.63.129.16",
            "169.254.169.254",
            "172.16.0.1",
            "192.0.2.1",
            "192.168.0.1",
            "198.18.0.1",
            "203.0.113.1",
            "224.0.0.1",
            "240.0.0.1",
            "::",
            "::1",
            "::ffff:127.0.0.1",
            "64:ff9b::a9fe:a9fe",
            "2001:db8::1",
            "2002:7f00:1::",
            "3fff::1",
            "fc00::1",
            "fe80::1",
            "ff01::1",
        ] {
            assert!(!public_ip(address.parse().unwrap()), "{address}");
        }
        for address in ["8.8.8.8", "1.1.1.1", "2606:4700:4700::1111"] {
            assert!(public_ip(address.parse().unwrap()), "{address}");
        }
    }

    #[tokio::test]
    async fn rejects_unsafe_destinations_before_fetching() {
        for address in [
            "file:///image.png",
            "https://user:pass@8.8.8.8/image.png",
            "http://8.8.8.8:8080/image.png",
            "http://localhost/image.png",
            "http://example.local/image.png",
            "http://2130706433/image.png",
            "http://[::ffff:127.0.0.1]/image.png",
        ] {
            assert_eq!(
                download_image(address).await,
                Err(UploadError::DownloadFailed),
                "{address}",
            );
        }
        let url = Url::parse("https://8.8.8.8/image.png").unwrap();
        let expected = "8.8.8.8:443".parse::<SocketAddr>().unwrap();
        assert_eq!(destination(&url).await.unwrap().addresses, vec![expected]);
    }

    #[tokio::test]
    async fn revalidates_redirects_and_bounds_remote_streams() {
        const BLOCKED_REDIRECT: &str = "https://8.8.8.8/blocked-redirect";
        const LOCAL_DESTINATION: &str = "https://127.0.0.1/internal";
        const SAFE_REDIRECT: &str = "https://8.8.8.8/safe-redirect";
        const SUCCESS: &str = "https://1.1.1.1/image";
        const OVERSIZE: &str = "https://1.1.1.1/oversize";
        let app = laravel::Application::configure()
            .replace_env(laravel::config::Env::default())
            .create();
        app.scope(async || {
            let mut png = Cursor::new(Vec::new());
            image::DynamicImage::new_rgb8(2, 2)
                .write_to(&mut png, ImageFormat::Png)
                .unwrap();
            let http = client::fake()
                .with(
                    BLOCKED_REDIRECT,
                    client::response().status(302).header("location", LOCAL_DESTINATION),
                )
                .with(
                    SAFE_REDIRECT,
                    client::response().status(307).header("location", SUCCESS),
                )
                .with(SUCCESS, client::response().body(png.into_inner()))
                .with(OVERSIZE, client::response().body(vec![0; MAX_UPLOAD_BYTES + 1]))
                .prevent_stray_requests();

            assert_eq!(download_image(BLOCKED_REDIRECT).await, Err(UploadError::DownloadFailed),);
            http.assert_sent_count(1);
            let downloaded = ImageUpload::prepare(None, Some(SAFE_REDIRECT)).await.unwrap().unwrap();
            assert_eq!(downloaded.extension, "png");
            assert_eq!(download_image(OVERSIZE).await, Err(UploadError::TooLarge));
            http.assert_sent_count(4);
        })
        .await;
    }

    #[tokio::test]
    async fn resolver_cannot_fall_back_to_unverified_dns() {
        use client::reqwest::dns::{Name, Resolve};

        let address = "8.8.8.8:443".parse::<SocketAddr>().unwrap();
        let resolver = PinnedDns {
            host: "example.com".into(),
            addresses: vec![address],
        };
        let known = resolver.resolve("example.com".parse::<Name>().unwrap()).await.unwrap();
        assert_eq!(known.collect::<Vec<_>>(), vec![address]);
        assert!(resolver.resolve("unknown.com".parse::<Name>().unwrap()).await.is_err());
    }
}
