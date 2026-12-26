const ELSE = "Update the browser, or open this page in a current Chrome or Edge on a computer.";

export const needs = async () => {
  if (!isSecureContext) {
    throw new Error("Browsers show this game only at an address that begins with https://. "
      + "Put https:// in front of the address of this page and open it again.");
  }
  if (!navigator.gpu) throw new Error(`This browser cannot show the game, because it has no WebGPU. ${ELSE}`);
  if (!(await navigator.gpu.requestAdapter())) {
    throw new Error("WebGPU finds no graphics card here. Turn on graphics acceleration in the settings of the browser "
      + "under System, start the browser again and load this page once more. An old driver can be the reason too.");
  }
};
export const plain = (error) => {
  if (error instanceof WebAssembly.CompileError || error instanceof WebAssembly.LinkError) {
    return `This browser cannot read the program of the game (${error.message}). ${ELSE}`;
  }
  return error?.message ?? String(error);
};
export const part = (loading) => loading.catch((error) => {
  console.warn(error);
  throw new Error("A part of the page could not be loaded. Look at your connection and load the page again.");
});
