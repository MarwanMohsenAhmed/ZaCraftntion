/* tslint:disable */
/* eslint-disable */

/**
 * Regenerate with seed + 1 from the HTML overlay.
 */
export function next_seed(): void;

/**
 * Regenerate with a time-derived random seed from the HTML overlay.
 */
export function random_seed(): void;

/**
 * Touch-button input from the HTML overlay.
 */
export function set_touch_input(action: string, pressed: boolean): void;

/**
 * Browser entry point.
 *
 * # Panics
 * Panics if the browser cannot create a winit event loop.
 */
export function start(): void;

/**
 * Toggle day/night from the HTML overlay.
 */
export function toggle_day(): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly next_seed: () => void;
    readonly random_seed: () => void;
    readonly set_touch_input: (a: number, b: number, c: number) => void;
    readonly start: () => void;
    readonly toggle_day: () => void;
    readonly wasm_bindgen_5250fd6ed7aeca90___convert__closures_____invoke___js_sys_13acf5cb523d87e1___Array__web_sys_f6c2d8065f4ea7d9___features__gen_ResizeObserver__ResizeObserver______true_: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen_5250fd6ed7aeca90___convert__closures_____invoke___wasm_bindgen_5250fd6ed7aeca90___JsValue__core_6a51abefd5362b2___result__Result_____wasm_bindgen_5250fd6ed7aeca90___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_5250fd6ed7aeca90___convert__closures_____invoke___wasm_bindgen_5250fd6ed7aeca90___sys__JsNullable_wgpu_d43030cda0df9042___backend__webgpu__webgpu_sys__gen_GpuError__GpuError___core_6a51abefd5362b2___result__Result_____wasm_bindgen_5250fd6ed7aeca90___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_5250fd6ed7aeca90___convert__closures_____invoke___wasm_bindgen_5250fd6ed7aeca90___sys__JsNullable_wgpu_d43030cda0df9042___backend__webgpu__webgpu_sys__gen_GpuError__GpuError___core_6a51abefd5362b2___result__Result_____wasm_bindgen_5250fd6ed7aeca90___JsError___true__16: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_5250fd6ed7aeca90___convert__closures_____invoke___wasm_bindgen_5250fd6ed7aeca90___sys__JsNullable_wgpu_d43030cda0df9042___backend__webgpu__webgpu_sys__gen_GpuError__GpuError___core_6a51abefd5362b2___result__Result_____wasm_bindgen_5250fd6ed7aeca90___JsError___true__17: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_5250fd6ed7aeca90___convert__closures_____invoke___wasm_bindgen_5250fd6ed7aeca90___JsValue______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_5250fd6ed7aeca90___convert__closures_____invoke___wasm_bindgen_5250fd6ed7aeca90___JsValue______true__10: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_5250fd6ed7aeca90___convert__closures_____invoke___wasm_bindgen_5250fd6ed7aeca90___JsValue______true__12: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_5250fd6ed7aeca90___convert__closures_____invoke___wasm_bindgen_5250fd6ed7aeca90___JsValue______true__13: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_5250fd6ed7aeca90___convert__closures_____invoke___wasm_bindgen_5250fd6ed7aeca90___JsValue______true__14: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_5250fd6ed7aeca90___convert__closures_____invoke___wasm_bindgen_5250fd6ed7aeca90___JsValue______true__15: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_5250fd6ed7aeca90___convert__closures_____invoke___wasm_bindgen_5250fd6ed7aeca90___JsValue______true__8: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_5250fd6ed7aeca90___convert__closures_____invoke___wasm_bindgen_5250fd6ed7aeca90___JsValue______true__9: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_5250fd6ed7aeca90___convert__closures_____invoke_______true_: (a: number, b: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __wbindgen_destroy_closure: (a: number, b: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
