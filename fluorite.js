/* @ts-self-types="./fluorite.d.ts" */
import * as wasm from "./fluorite_bg.wasm";
import { __wbg_set_wasm } from "./fluorite_bg.js";

__wbg_set_wasm(wasm);
wasm.__wbindgen_start();
export {
    add, initialize, setCameraPos, setCameraRotation, setCameraZoom, setScene
} from "./fluorite_bg.js";
