# Security and compatibility

NEGATIVE uses the installed Evergreen WebView2 Runtime. Keep that runtime and Windows updated. The host leaves WebView2's renderer sandbox, site isolation, TLS checks, and download flow at runtime defaults.

Web content is rendered in WebView2 controllers. The host registers no privileged JavaScript bridge, disables WebView2 web messaging and host objects, and adds no page scripts. Native UI state lives outside the renderer. Top-level navigations accept HTTP and HTTPS URLs without embedded credentials, plus the engine's internal empty page. WebView2 handles subresource security. External application protocols are outside this build's navigation surface.

User-initiated web popups create a tab in the same environment and preserve the opener relationship through the WebView2 popup API. Other popup requests are blocked. Some legitimate sites may require a scripted popup or external protocol. Site permissions and downloads use the runtime's default behavior. A separate `--profile` path changes the data location and does not provide ephemeral private browsing.

See [Microsoft’s WebView2 security guidance](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/security).
