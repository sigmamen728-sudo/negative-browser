(() => {
    if (window.top !== window || location.origin !== "https://www.google.com" ||
        location.pathname !== "/search") return;

    const logo = document.querySelector('header a#logo, form a#logo, a#logo, header img[alt="Google"], form img[alt="Google"]');
    if (!logo) return;
    const label = document.createElement("span");
    const source = document.createElement("small");
    const brand = "__BROWSER_NAME__";
    const imageData = "__SEARCH_LOGO_BASE64__";
    label.textContent = brand;
    source.textContent = document.documentElement.lang.startsWith("tr") ? "Sonuçlar: Google" : "Results: Google";
    label.style.cssText = "display:flex;flex-direction:column;justify-content:center;min-height:30px;line-height:1.05;font:700 15px/1.05 system-ui,sans-serif;letter-spacing:-.02em;white-space:nowrap;color:inherit";
    source.style.cssText = "font:400 9px/1.3 system-ui,sans-serif;letter-spacing:normal";
    if (imageData) {
        const image = document.createElement("img");
        const height = brand === "babaogul" ? 97 : 69;
        image.alt = brand;
        image.width = 480;
        image.height = height;
        image.style.cssText = `display:block;width:clamp(124px,16vw,180px);height:auto;aspect-ratio:480/${height};object-fit:contain;object-position:left center`;
        if (brand === "babaogul") image.style.filter = "drop-shadow(0 0 1px #d9c7ff)";
        image.addEventListener("error", () => image.replaceWith(document.createTextNode(brand)), {once:true});
        image.src = "data:image/webp;base64," + imageData;
        label.style.textDecoration = "none";
        label.style.width = "max-content";
        label.replaceChildren(image);
        const fitLogo = () => {
            if (!image.isConnected) return;
            const field = document.querySelector('textarea[name="q"], input[name="q"]');
            const logoBox = image.getBoundingClientRect();
            const fieldBox = field?.getBoundingClientRect();
            const beside = fieldBox && fieldBox.width > 0 && fieldBox.left > logoBox.left
                && fieldBox.top < logoBox.bottom + 24 && fieldBox.bottom > logoBox.top - 24;
            image.style.maxWidth = beside
                ? Math.max(0, Math.floor(fieldBox.left - logoBox.left - 42)) + "px"
                : "";
        };
        requestAnimationFrame(fitLogo);
        window.addEventListener("resize", fitLogo, {passive:true});
    }
    label.append(source);
    label.dataset.browserSearchBrand = "__BROWSER_NAME__";
    if (logo.matches("a")) {
        logo.replaceChildren(label);
        logo.setAttribute("aria-label", brand + " · " + source.textContent);
    } else {
        logo.replaceWith(label);
    }
})();
