/* tslint:disable */
/* eslint-disable */

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly main: (a: number, b: number) => number;
    readonly wasm_bindgen_130bafbd9f36034c___convert__closures_____invoke___js_sys_10ad0d470fbeece5___Array__web_sys_8ce5b14128ad3b03___features__gen_ResizeObserver__ResizeObserver______true_: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen_130bafbd9f36034c___convert__closures_____invoke___wasm_bindgen_130bafbd9f36034c___JsValue__core_d941ad8722425d2e___result__Result_____wasm_bindgen_130bafbd9f36034c___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_130bafbd9f36034c___convert__closures_____invoke___js_sys_10ad0d470fbeece5___Array______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_130bafbd9f36034c___convert__closures_____invoke___js_sys_10ad0d470fbeece5___Array______true__4: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_130bafbd9f36034c___convert__closures_____invoke___wasm_bindgen_130bafbd9f36034c___JsValue______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_130bafbd9f36034c___convert__closures_____invoke___web_sys_8ce5b14128ad3b03___features__gen_FocusEvent__FocusEvent______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_130bafbd9f36034c___convert__closures_____invoke___web_sys_8ce5b14128ad3b03___features__gen_FocusEvent__FocusEvent______true__6: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_130bafbd9f36034c___convert__closures_____invoke___web_sys_8ce5b14128ad3b03___features__gen_PageTransitionEvent__PageTransitionEvent______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_130bafbd9f36034c___convert__closures_____invoke___web_sys_8ce5b14128ad3b03___features__gen_WheelEvent__WheelEvent______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_130bafbd9f36034c___convert__closures_____invoke___web_sys_8ce5b14128ad3b03___features__gen_WheelEvent__WheelEvent______true__9: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_130bafbd9f36034c___convert__closures_____invoke_______true_: (a: number, b: number) => void;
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
