import wasm from "./wasm/jam_wasm.js";

export function parse(source) {
  return JSON.parse(wasm.parse(source));
}
