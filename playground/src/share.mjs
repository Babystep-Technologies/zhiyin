// Share links (F15): the whole source lives in the link, after the `#`, so
// sharing needs no server or storage. The text is UTF-8, compressed with
// deflate (raw), then base64url-encoded. The version is in the path
// (`/v0.1/#…`), so an old link opens the playground it was written for.

const toBase64Url = (bytes) => {
  let binary = "";
  for (const b of bytes) binary += String.fromCharCode(b);
  return btoa(binary).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
};

const fromBase64Url = (text) => {
  const base64 = text.replace(/-/g, "+").replace(/_/g, "/");
  const binary = atob(base64 + "=".repeat((4 - (base64.length % 4)) % 4));
  return Uint8Array.from(binary, (c) => c.charCodeAt(0));
};

async function pipe(bytes, stream) {
  const out = new Response(new Blob([bytes]).stream().pipeThrough(stream));
  return new Uint8Array(await out.arrayBuffer());
}

/** The `#` part of a share link for `source` (without the `#`). */
export async function encodeSource(source) {
  const packed = await pipe(new TextEncoder().encode(source), new CompressionStream("deflate-raw"));
  return toBase64Url(packed);
}

/** The source in a share link's `#` part; throws if it is not one. */
export async function decodeSource(fragment) {
  const unpacked = await pipe(fromBase64Url(fragment), new DecompressionStream("deflate-raw"));
  return new TextDecoder("utf-8", { fatal: true }).decode(unpacked);
}

/** The full share link for `source`, on this page's versioned path. */
export async function shareLink(source) {
  return `${location.origin}${location.pathname}#${await encodeSource(source)}`;
}
