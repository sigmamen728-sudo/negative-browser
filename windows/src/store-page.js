(() => {
    if (window.top !== window || location.origin !== "https://chromewebstore.google.com") return;
    const isProduct = () => /^\/detail\/(?:[^/]+\/)?[a-p]{32}\/?$/.test(location.pathname);
    const storeLabel = /^(?:add to (?:chrome|edge)|remove from (?:chrome|edge)|(?:chrome|edge)[’']?\s*(?:a ekle|dan kaldır)|uzantıyı ekle)$/iu;
    const reserved = "https://chromewebstore.google.com/.well-known/negative-install";
    const removeRoute = "https://chromewebstore.google.com/.well-known/negative-remove";
    const brand = "__BROWSER_NAME__";
    const installed = () => Array.isArray(window.__browserStoreInstalled)
        && window.__browserStoreInstalled.includes(location.pathname.split("/").filter(Boolean).at(-1));

    function addBrowserButton() {
        const existing = document.querySelector("[data-browser-store-install]");
        if (!isProduct()) { existing?.remove(); return; }
        const turkish = document.documentElement.lang.toLowerCase().startsWith("tr");
        const label = installed()
            ? (turkish ? (brand === "babaogul" ? "babaogul’dan çıkar" : "NEGATIVE’den çıkar") : `Remove from ${brand}`)
            : turkish
            ? (brand === "babaogul" ? "babaogul’a ekle" : "NEGATIVE’e ekle")
            : `Add to ${brand}`;
        if (existing) {
            if (existing.textContent !== label) existing.textContent = label;
            return;
        }
        const original = [...document.querySelectorAll('button:not([data-browser-store-install]),[role="button"]:not([data-browser-store-install])')].find(button =>
            [button.getAttribute("aria-label"), button.textContent].some(text => storeLabel.test(text?.trim())));
        if (!original) return;
        const install = document.createElement("button");
        install.type = "button";
        install.dataset.browserStoreInstall = "";
        install.textContent = label;
        install.title = brand;
        install.style.cssText = "padding:8px 20px;min-height:40px;border:1px solid #777;border-radius:20px;color:#fff;background:#222;cursor:pointer;font:600 14px system-ui,sans-serif";
        install.addEventListener("click", event => {
            if (!event.isTrusted || !isProduct()) return;
            event.preventDefault();
            location.assign(installed() ? removeRoute : reserved);
        });
        original.hidden = true;
        original.style.setProperty("display", "none", "important");
        original.after(install);
    }

    addBrowserButton();
    window.addEventListener("browser-store-state", addBrowserButton);
    new MutationObserver(addBrowserButton).observe(document.body, {childList:true, subtree:true});
})();
