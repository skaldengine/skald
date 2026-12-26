class Mouth extends AudioWorkletProcessor {
  constructor() {
    super();
    [this.waiting, this.at, this.used, this.told] = [[], 0, 0, 0];
    this.port.onmessage = (e) => this.waiting.push(e.data);
  }
  process(_, [[left, right]]) {
    for (let i = 0; i < left.length && this.waiting.length; i++) {
      const now = this.waiting[0];
      left[i] = now[this.at];
      right[i] = now[this.at + 1];
      this.at += 2;
      this.used += 1;
      if (this.at >= now.length) {
        this.waiting.shift();
        this.at = 0;
      }
    }
    if (this.used - this.told >= 512) {
      this.told = this.used;
      this.port.postMessage(this.used);
    }
    return true;
  }
}
registerProcessor("mouth", Mouth);
