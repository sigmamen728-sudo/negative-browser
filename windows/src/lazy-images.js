(() => {
    const images = document.images;
    const candidates = [];
    const bottom = innerHeight * 2;
    for (let i = 0; i < images.length && i < 160; i++) {
        const img = images[i];
        if (!img.complete && !img.hasAttribute('loading') && img.fetchPriority !== 'high'
            && img.getBoundingClientRect().top >= bottom) candidates.push(img);
    }
    for (const img of candidates) img.loading = 'lazy';
})();
