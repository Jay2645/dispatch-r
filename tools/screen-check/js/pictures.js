// Work on pictures (PNG screenshots), done in a page because a page has a canvas. Each method is called
// with one argument through js_with() in session.py. This file is one JavaScript object literal.
({
  // Loads an image from a data URL.
  loadImage(url) {
    return new Promise((done, fail) => {
      const image = new Image();
      image.onload = () => done(image);
      image.onerror = () => fail(new Error('a picture of the page could not be read'));
      image.src = url;
    });
  },

  // The pixels of an image.
  pixelsOf(image) {
    const canvas = document.createElement('canvas');
    canvas.width = image.width;
    canvas.height = image.height;
    const g = canvas.getContext('2d');
    g.drawImage(image, 0, 0);
    return g.getImageData(0, 0, image.width, image.height);
  },

  // The average lightness of a PNG given as base64, 0 to 255 (the luminance weights on the stored values).
  async meanLuma(b64) {
    const d = this.pixelsOf(await this.loadImage('data:image/png;base64,' + b64)).data;
    let sum = 0;
    for (let k = 0; k < d.length; k += 4) sum += 0.2126 * d[k] + 0.7152 * d[k + 1] + 0.0722 * d[k + 2];
    return sum / (d.length / 4);
  },

  // Measures how well each text stands out from its background. The result is a
  // list with one contrast ratio for each text. The caller passes in pictures
  // of the page. Each picture shows one strip of the page. The caller also
  // gives the y position where each strip starts. For each text, the caller
  // gives the color of the text and a list of rectangles on the page. The
  // function compares the color with every background pixel inside those
  // rectangles.
  // `worst` is the share of the pixels to ignore. If `worst` is 0.03, the
  // function ignores the 3% of the pixels with the lowest contrast. The result
  // for the text is the lowest contrast ratio among the remaining pixels.
  async worstAroundText([strips, items, worst]) {
    const pictures = [];
    for (const [b64, top] of strips) {
      const image = await this.loadImage('data:image/png;base64,' + b64);
      pictures.push({ pixels: this.pixelsOf(image), top, width: image.width, height: image.height });
    }
    return items.map(({ rects, color }) => {
      const ratios = [];
      for (const [rx, ry, rw, rh] of rects)
        for (const { pixels, top, width, height } of pictures) {
          // Whole pixels inside the rectangle and this strip only.
          const x0 = Math.max(Math.ceil(rx), 0),
            x1 = Math.min(Math.floor(rx + rw), width);
          const y0 = Math.max(Math.ceil(ry), top),
            y1 = Math.min(Math.floor(ry + rh), top + height);
          if (x1 - x0 < 1 || y1 - y0 < 1) continue;
          const a = color[3];
          for (let y = y0; y < y1; y++)
            for (let x = x0; x < x1; x++) {
              const k = ((y - top) * width + x) * 4,
                d = pixels.data;
              const text = this.lum([
                a * color[0] + (1 - a) * d[k],
                a * color[1] + (1 - a) * d[k + 1],
                a * color[2] + (1 - a) * d[k + 2],
              ]);
              const back = this.lum([d[k], d[k + 1], d[k + 2]]);
              ratios.push((Math.max(text, back) + 0.05) / (Math.min(text, back) + 0.05));
            }
        }
      ratios.sort((p, q) => p - q);
      return ratios.length ? ratios[Math.floor(ratios.length * worst)] : null; // no background pixel was seen
    });
  },
});
