// Minimal `next/server` stub for rust-anything record: just enough surface for
// route modules to import. NextResponse.json/redirect mirror the real classes'
// observable shape (a Response); recordings serialize Response to {} anyway.
export class NextResponse extends Response {
  static json(data, init) {
    const headers = new Headers(init?.headers);
    if (!headers.has("content-type")) headers.set("content-type", "application/json");
    return new NextResponse(JSON.stringify(data), { ...init, headers, status: init?.status ?? 200 });
  }
  static redirect(url, init) {
    const headers = new Headers(init?.headers);
    headers.set("location", String(url));
    return new NextResponse(null, { ...init, headers, status: init?.status ?? 307 });
  }
}
