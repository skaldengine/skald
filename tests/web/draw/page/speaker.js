const RATE = 48000;
const AHEAD = 0.09;
const MOST = 4096;

export class Speaker {
  static async open() {
    const context = new AudioContext({ sampleRate: RATE, latencyHint: "interactive" });
    await context.audioWorklet.addModule(new URL("mouth.js", import.meta.url));
    context.resume();
    return new Speaker(context);
  }
  constructor(context) {
    [this.context, this.sent, this.used, this.heard] = [context, 0, 0, 0];
    this.mouth = new AudioWorkletNode(context, "mouth", { numberOfInputs: 0, outputChannelCount: [2] });
    this.mouth.port.onmessage = (e) => { this.used = e.data; };
    this.mouth.connect(context.destination);
  }
  feed(stage) {
    if (this.context.state !== "running") return;
    const lacks = Math.round(AHEAD * RATE) - (this.sent - this.used);
    if (lacks <= 0) return;
    const sound = stage.sound(Math.min(lacks, MOST));
    this.heard = sound.reduce((most, x) => Math.max(most, Math.abs(x)), this.heard);
    this.sent += sound.length / 2;
    this.mouth.port.postMessage(sound, [sound.buffer]);
  }
  rest(on) {
    if (on) this.context.suspend();
    else if (this.context.state !== "running") this.context.resume();
  }
}
