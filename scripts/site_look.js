() => {
  const canvas = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  const rgba = (colour) => {
    canvas.clearRect(0, 0, 1, 1);
    canvas.fillStyle = colour;
    canvas.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = canvas.getImageData(0, 0, 1, 1).data;
    return [r, g, b, a / 255];
  };
  const over = (top, below) => [0, 1, 2].map((i) => top[i] * top[3] + below[i] * (1 - top[3]));
  const light = (colour) => {
    const [r, g, b] = colour.map((v) => ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const ground = (node) => {
    const layers = [];
    for (let e = node; e; e = e.parentElement) layers.push(rgba(getComputedStyle(e).backgroundColor));
    return layers.reverse().reduce((below, top) => over(top, below), dark ? [0, 0, 0] : [255, 255, 255]);
  };
  const dark = matchMedia("(prefers-color-scheme: dark)").matches;
  const name = (e) => `${e.tagName.toLowerCase()}${e.className && e.className.trim ? "." + e.className.trim() : ""}`;
  const found = new Set();

  const wide = document.documentElement.clientWidth;
  if (document.documentElement.scrollWidth > wide + 1) {
    const out = [...document.body.querySelectorAll("*")].find((e) => e.getBoundingClientRect().right > wide + 1);
    found.add(`wider than the window: ${document.documentElement.scrollWidth} of ${wide}, ${out ? name(out) : "?"}`);
  }
  for (const img of document.images) {
    const file = img.currentSrc || img.src;
    if (img.complete && !img.naturalWidth) found.add(`picture does not show: ${file}`);
    if (!img.hasAttribute("alt")) found.add(`picture without a text: ${file}`);
  }
  const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (texts.nextNode()) {
    const e = texts.currentNode.parentElement;
    const words = texts.currentNode.data.trim();
    if (!words || !e.checkVisibility() || e.closest("svg, video, script, style, .skip")) continue;
    const style = getComputedStyle(e);
    const below = ground(e);
    const [a, b] = [light(over(rgba(style.color), below)), light(below)].sort((x, y) => y - x);
    const size = parseFloat(style.fontSize);
    const least = size >= 24 || (size >= 18.66 && style.fontWeight >= 700) ? 3 : 4.5;
    const ratio = (a + 0.05) / (b + 0.05);
    if (ratio < least) found.add(`hard to read, ${ratio.toFixed(1)} to 1: ${name(e)} "${words.slice(0, 30)}"`);
  }
  const offered = document.querySelector('meta[name="color-scheme"]')?.content ?? "";
  if (offered.includes(dark ? "dark" : "light") && light(ground(document.body)) > 0.5 === dark) found.add(`not ${dark ? "dark" : "light"} although asked for`);
  return [...found];
}
