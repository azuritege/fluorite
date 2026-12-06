/**
 * @param {number} left
 * @param {number} right
 * @returns {number}
 */
export function add(left, right) {
    const ret = wasm.add(left, right);
    return ret >>> 0;
}

/**
 * Initializes the renderer on `canvas` and starts a `requestAnimationFrame`
 * loop that draws the current scene.
 * @param {HTMLCanvasElement} canvas
 */
export function initialize(canvas) {
    const ret = wasm.initialize(canvas);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * Sets the world position at the top-left of the canvas. A scene's `camera`
 * object with a `position` overrides this; see `setScene`.
 * @param {number} x
 * @param {number} y
 */
export function setCameraPos(x, y) {
    wasm.setCameraPos(x, y);
}

/**
 * Sets the camera rotation in radians, around the center of the canvas.
 * @param {number} radians
 */
export function setCameraRotation(radians) {
    wasm.setCameraRotation(radians);
}

/**
 * Sets the zoom factor (1 = normal). Must be finite and greater than 0.
 * @param {number} zoom
 */
export function setCameraZoom(zoom) {
    const ret = wasm.setCameraZoom(zoom);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * Replaces the current scene.
 *
 * ```js
 * setScene({ objects: [{ name: "Object", components: [
 *     { type: "position",  data: { x: 10, y: 10 } },
 *     { type: "rectangle", data: { width: 50, height: 50 } },
 * ]}]});
 * ```
 *
 * Supported components: position, rectangle, circle, text, anchor, outline,
 * camera (zoom), scale, rotation (degrees), opacity, area, body and behavior. Missing fields use the
 * editor's defaults. `area` adds a collider, and `body` makes the object move
 * under gravity (see the physics module). On error the existing scene is left
 * untouched.
 *
 * A `behavior` component holds a script, run by fluorite: `Create` events run once
 * when the scene is set, `Update` events every frame (before physics), and `Destroy`
 * events when a script destroys the object. See the `script` module for the format.
 * Script errors are written to the console and stop that object's script.
 *
 * An object with a `camera` component drives the camera every frame (the
 * first one wins if there are several): its zoom always applies, its
 * `position` is the world point shown at the center of the canvas, and its
 * `rotation` (degrees) rotates the view. A camera object without a `position`
 * or `rotation` leaves those to `setCameraPos` / `setCameraRotation`, and it
 * overrides `setCameraZoom`.
 * @param {any} scene
 */
export function setScene(scene) {
    const ret = wasm.setScene(scene);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}
export function __wbg___wbindgen_boolean_get_4f1baf9a00be3c74(arg0) {
    const v = arg0;
    const ret = typeof(v) === 'boolean' ? v : undefined;
    return isLikeNone(ret) ? 0xFFFFFF : ret ? 1 : 0;
}
export function __wbg___wbindgen_debug_string_f249a2a76caa9a55(arg0, arg1) {
    const ret = debugString(arg1);
    const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}
export function __wbg___wbindgen_is_null_c22311b1cc228e3a(arg0) {
    const ret = arg0 === null;
    return ret;
}
export function __wbg___wbindgen_is_undefined_be5b34249ff1fc15(arg0) {
    const ret = arg0 === undefined;
    return ret;
}
export function __wbg___wbindgen_number_get_934b640d0889af78(arg0, arg1) {
    const obj = arg1;
    const ret = typeof(obj) === 'number' ? obj : undefined;
    getDataViewMemory0().setFloat64((arg0 >>> 0) + 8 * 1, isLikeNone(ret) ? 0 : ret, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, !isLikeNone(ret), true);
}
export function __wbg___wbindgen_string_get_7ce8eee7fd327545(arg0, arg1) {
    const obj = arg1;
    const ret = typeof(obj) === 'string' ? obj : undefined;
    var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    var len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}
export function __wbg___wbindgen_throw_4c88d8bf264fd984(arg0, arg1) {
    throw new Error(getStringFromWasm0(arg0, arg1));
}
export function __wbg__wbg_cb_unref_09736879a3f67559(arg0) {
    arg0._wbg_cb_unref();
}
export function __wbg_activeTexture_89cef8c297ad0698(arg0, arg1) {
    arg0.activeTexture(arg1 >>> 0);
}
export function __wbg_addEventListener_847fd86b8c33ec43() { return handleError(function (arg0, arg1, arg2, arg3) {
    arg0.addEventListener(getStringFromWasm0(arg1, arg2), arg3);
}, arguments); }
export function __wbg_attachShader_3ed301cc92db59f6(arg0, arg1, arg2) {
    arg0.attachShader(arg1, arg2);
}
export function __wbg_axes_27b88b4eb3f1c9e8(arg0) {
    const ret = arg0.axes;
    return ret;
}
export function __wbg_bindBuffer_cbc9075f76fffa51(arg0, arg1, arg2) {
    arg0.bindBuffer(arg1 >>> 0, arg2);
}
export function __wbg_bindTexture_a23350e1b573ddfd(arg0, arg1, arg2) {
    arg0.bindTexture(arg1 >>> 0, arg2);
}
export function __wbg_bindVertexArray_cc64c48bf67ab8d4(arg0, arg1) {
    arg0.bindVertexArray(arg1);
}
export function __wbg_blendFunc_378a3be8ab6cb7d0(arg0, arg1, arg2) {
    arg0.blendFunc(arg1 >>> 0, arg2 >>> 0);
}
export function __wbg_bufferData_9eb9c4c5053ac480(arg0, arg1, arg2, arg3) {
    arg0.bufferData(arg1 >>> 0, arg2, arg3 >>> 0);
}
export function __wbg_button_653210370515dd71(arg0) {
    const ret = arg0.button;
    return ret;
}
export function __wbg_buttons_94a35f2b0c63a35a(arg0) {
    const ret = arg0.buttons;
    return ret;
}
export function __wbg_clearColor_195b5a731bca5836(arg0, arg1, arg2, arg3, arg4) {
    arg0.clearColor(arg1, arg2, arg3, arg4);
}
export function __wbg_clear_ccb3d618da90fea3(arg0, arg1) {
    arg0.clear(arg1 >>> 0);
}
export function __wbg_clientHeight_b40e8971aed9fa2b(arg0) {
    const ret = arg0.clientHeight;
    return ret;
}
export function __wbg_clientWidth_269ea87f17b863bf(arg0) {
    const ret = arg0.clientWidth;
    return ret;
}
export function __wbg_clientX_7207eed549b03753(arg0) {
    const ret = arg0.clientX;
    return ret;
}
export function __wbg_clientY_3371139730cd6f74(arg0) {
    const ret = arg0.clientY;
    return ret;
}
export function __wbg_compileShader_11eb6754e9b15970(arg0, arg1) {
    arg0.compileShader(arg1);
}
export function __wbg_connected_26ebb89ef63ebae6(arg0) {
    const ret = arg0.connected;
    return ret;
}
export function __wbg_createBuffer_2c27ad5f899d418d(arg0) {
    const ret = arg0.createBuffer();
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}
export function __wbg_createElement_de4a31ed2fb252be() { return handleError(function (arg0, arg1, arg2) {
    const ret = arg0.createElement(getStringFromWasm0(arg1, arg2));
    return ret;
}, arguments); }
export function __wbg_createProgram_ea784724f6f0074f(arg0) {
    const ret = arg0.createProgram();
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}
export function __wbg_createShader_9754a1e4ef374e84(arg0, arg1) {
    const ret = arg0.createShader(arg1 >>> 0);
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}
export function __wbg_createTexture_3287f26407473071(arg0) {
    const ret = arg0.createTexture();
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}
export function __wbg_createVertexArray_1293d2ffa8346be2(arg0) {
    const ret = arg0.createVertexArray();
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}
export function __wbg_deleteTexture_1653a9994a44215e(arg0, arg1) {
    arg0.deleteTexture(arg1);
}
export function __wbg_document_3b5c3071b43e97ee(arg0) {
    const ret = arg0.document;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}
export function __wbg_drawArrays_a9c18db2e94f4a82(arg0, arg1, arg2, arg3) {
    arg0.drawArrays(arg1 >>> 0, arg2, arg3);
}
export function __wbg_enableVertexAttribArray_eeecc6185af24227(arg0, arg1) {
    arg0.enableVertexAttribArray(arg1 >>> 0);
}
export function __wbg_enable_e955d456ef6b93f7(arg0, arg1) {
    arg0.enable(arg1 >>> 0);
}
export function __wbg_error_d1fc0193610e0e39(arg0) {
    console.error(arg0);
}
export function __wbg_fillText_89d353a9ad9f4a1a() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
    arg0.fillText(getStringFromWasm0(arg1, arg2), arg3, arg4);
}, arguments); }
export function __wbg_getAttribLocation_239fdc3b9bf96547(arg0, arg1, arg2, arg3) {
    const ret = arg0.getAttribLocation(arg1, getStringFromWasm0(arg2, arg3));
    return ret;
}
export function __wbg_getBoundingClientRect_329ca748ec918b0c(arg0) {
    const ret = arg0.getBoundingClientRect();
    return ret;
}
export function __wbg_getContext_d93f904b714852ae() { return handleError(function (arg0, arg1, arg2) {
    const ret = arg0.getContext(getStringFromWasm0(arg1, arg2));
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}, arguments); }
export function __wbg_getGamepads_5be880521b3ecfaa() { return handleError(function (arg0) {
    const ret = arg0.getGamepads();
    return ret;
}, arguments); }
export function __wbg_getProgramInfoLog_01799fd7b07b7f3c(arg0, arg1, arg2) {
    const ret = arg1.getProgramInfoLog(arg2);
    var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    var len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}
export function __wbg_getProgramParameter_1e7562e7d66170c3(arg0, arg1, arg2) {
    const ret = arg0.getProgramParameter(arg1, arg2 >>> 0);
    return ret;
}
export function __wbg_getShaderInfoLog_3cfe5b3e097d0f2d(arg0, arg1, arg2) {
    const ret = arg1.getShaderInfoLog(arg2);
    var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    var len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}
export function __wbg_getShaderParameter_fc64069fbc010d19(arg0, arg1, arg2) {
    const ret = arg0.getShaderParameter(arg1, arg2 >>> 0);
    return ret;
}
export function __wbg_getUniformLocation_6352e0669c8f5393(arg0, arg1, arg2, arg3) {
    const ret = arg0.getUniformLocation(arg1, getStringFromWasm0(arg2, arg3));
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}
export function __wbg_get_2080c49015e35254() { return handleError(function (arg0, arg1) {
    const ret = Reflect.get(arg0, arg1);
    return ret;
}, arguments); }
export function __wbg_get_unchecked_e6325ad374eff861(arg0, arg1) {
    const ret = arg0[arg1 >>> 0];
    return ret;
}
export function __wbg_height_ac6f1c3f49c13fe2(arg0) {
    const ret = arg0.height;
    return ret;
}
export function __wbg_instanceof_CanvasRenderingContext2d_72a60be8aaadecab(arg0) {
    let result;
    try {
        result = arg0 instanceof CanvasRenderingContext2D;
    } catch (_) {
        result = false;
    }
    const ret = result;
    return ret;
}
export function __wbg_instanceof_Element_05dbb22ded594343(arg0) {
    let result;
    try {
        result = arg0 instanceof Element;
    } catch (_) {
        result = false;
    }
    const ret = result;
    return ret;
}
export function __wbg_instanceof_GamepadButton_db22ff43074e1ad4(arg0) {
    let result;
    try {
        result = arg0 instanceof GamepadButton;
    } catch (_) {
        result = false;
    }
    const ret = result;
    return ret;
}
export function __wbg_instanceof_Gamepad_7900b439501ad012(arg0) {
    let result;
    try {
        result = arg0 instanceof Gamepad;
    } catch (_) {
        result = false;
    }
    const ret = result;
    return ret;
}
export function __wbg_instanceof_HtmlCanvasElement_89f280683e987b9e(arg0) {
    let result;
    try {
        result = arg0 instanceof HTMLCanvasElement;
    } catch (_) {
        result = false;
    }
    const ret = result;
    return ret;
}
export function __wbg_instanceof_Object_97e16a01fd368661(arg0) {
    let result;
    try {
        result = arg0 instanceof Object;
    } catch (_) {
        result = false;
    }
    const ret = result;
    return ret;
}
export function __wbg_instanceof_WebGl2RenderingContext_de6feb460369d6c6(arg0) {
    let result;
    try {
        result = arg0 instanceof WebGL2RenderingContext;
    } catch (_) {
        result = false;
    }
    const ret = result;
    return ret;
}
export function __wbg_instanceof_Window_5cf453f5639aa1a2(arg0) {
    let result;
    try {
        result = arg0 instanceof Window;
    } catch (_) {
        result = false;
    }
    const ret = result;
    return ret;
}
export function __wbg_isArray_bcf1376d0d732d08(arg0) {
    const ret = Array.isArray(arg0);
    return ret;
}
export function __wbg_key_76125a528069feff(arg0, arg1) {
    const ret = arg1.key;
    const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}
export function __wbg_keys_105f5c0857898f84(arg0) {
    const ret = Object.keys(arg0);
    return ret;
}
export function __wbg_left_9df47701ff317a35(arg0) {
    const ret = arg0.left;
    return ret;
}
export function __wbg_length_b03a0fabb109b1e9(arg0) {
    const ret = arg0.length;
    return ret;
}
export function __wbg_linkProgram_99848b73f1ebab5f(arg0, arg1) {
    arg0.linkProgram(arg1);
}
export function __wbg_log_ff86bbb34c295e21(arg0) {
    console.log(arg0);
}
export function __wbg_measureText_d831259b682a3f7d() { return handleError(function (arg0, arg1, arg2) {
    const ret = arg0.measureText(getStringFromWasm0(arg1, arg2));
    return ret;
}, arguments); }
export function __wbg_navigator_c17f443a6fe5d38d(arg0) {
    const ret = arg0.navigator;
    return ret;
}
export function __wbg_new_cd4348290afae586() {
    const ret = new Object();
    return ret;
}
export function __wbg_pixelStorei_6dd56b4da047c480(arg0, arg1, arg2) {
    arg0.pixelStorei(arg1 >>> 0, arg2);
}
export function __wbg_pressed_5508f4e84425b2ee(arg0) {
    const ret = arg0.pressed;
    return ret;
}
export function __wbg_preventDefault_cfb06b02e7406899(arg0) {
    arg0.preventDefault();
}
export function __wbg_random_df36b90cd78a7d54() {
    const ret = Math.random();
    return ret;
}
export function __wbg_requestAnimationFrame_9ba49d36a19ca83c() { return handleError(function (arg0, arg1) {
    const ret = arg0.requestAnimationFrame(arg1);
    return ret;
}, arguments); }
export function __wbg_set_fillStyle_95fde67582a9c695(arg0, arg1, arg2) {
    arg0.fillStyle = getStringFromWasm0(arg1, arg2);
}
export function __wbg_set_font_aa0c0c514c73a5fa(arg0, arg1, arg2) {
    arg0.font = getStringFromWasm0(arg1, arg2);
}
export function __wbg_set_height_ae0610d318c3428c(arg0, arg1) {
    arg0.height = arg1 >>> 0;
}
export function __wbg_set_textBaseline_ff2e3c5c84684b23(arg0, arg1, arg2) {
    arg0.textBaseline = getStringFromWasm0(arg1, arg2);
}
export function __wbg_set_width_5f89a551b5472887(arg0, arg1) {
    arg0.width = arg1 >>> 0;
}
export function __wbg_shaderSource_519d0f56b613b2f9(arg0, arg1, arg2, arg3) {
    arg0.shaderSource(arg1, getStringFromWasm0(arg2, arg3));
}
export function __wbg_static_accessor_GLOBAL_THIS_003ee833af9699fc() {
    const ret = typeof globalThis === 'undefined' ? undefined : globalThis;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}
export function __wbg_static_accessor_GLOBAL_e4293fb22cbe77da() {
    const ret = typeof global === 'undefined' ? undefined : global;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}
export function __wbg_static_accessor_SELF_53bb20457401453d() {
    const ret = typeof self === 'undefined' ? undefined : self;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}
export function __wbg_static_accessor_WINDOW_b5e0810bfecb7feb() {
    const ret = typeof window === 'undefined' ? undefined : window;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}
export function __wbg_tagName_775bb05619a5c52f(arg0, arg1) {
    const ret = arg1.tagName;
    const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
    getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
}
export function __wbg_target_e5cd9c7aa87dd8df(arg0) {
    const ret = arg0.target;
    return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
}
export function __wbg_texImage2D_124290bfbb2c4a8f() { return handleError(function (arg0, arg1, arg2, arg3, arg4, arg5, arg6) {
    arg0.texImage2D(arg1 >>> 0, arg2, arg3, arg4 >>> 0, arg5 >>> 0, arg6);
}, arguments); }
export function __wbg_texParameteri_e24e4fdc17153838(arg0, arg1, arg2, arg3) {
    arg0.texParameteri(arg1 >>> 0, arg2 >>> 0, arg3);
}
export function __wbg_top_2d45cda4e060d8bf(arg0) {
    const ret = arg0.top;
    return ret;
}
export function __wbg_uniform1f_fe417acc7c7a1dc5(arg0, arg1, arg2) {
    arg0.uniform1f(arg1, arg2);
}
export function __wbg_uniform1i_778a02a48ecdceed(arg0, arg1, arg2) {
    arg0.uniform1i(arg1, arg2);
}
export function __wbg_uniform2f_7e4c627c4106dd3f(arg0, arg1, arg2, arg3) {
    arg0.uniform2f(arg1, arg2, arg3);
}
export function __wbg_uniform3f_6f94179d13a10f48(arg0, arg1, arg2, arg3, arg4) {
    arg0.uniform3f(arg1, arg2, arg3, arg4);
}
export function __wbg_uniformMatrix4fv_edd2b51dbb1caffd(arg0, arg1, arg2, arg3, arg4) {
    arg0.uniformMatrix4fv(arg1, arg2 !== 0, getArrayF32FromWasm0(arg3, arg4));
}
export function __wbg_useProgram_d9c24a7d8632c4c1(arg0, arg1) {
    arg0.useProgram(arg1);
}
export function __wbg_value_6c3df9cc1c6b6185(arg0) {
    const ret = arg0.value;
    return ret;
}
export function __wbg_vertexAttribPointer_39b706eb26c50057(arg0, arg1, arg2, arg3, arg4, arg5, arg6) {
    arg0.vertexAttribPointer(arg1 >>> 0, arg2, arg3 >>> 0, arg4 !== 0, arg5, arg6);
}
export function __wbg_viewport_cdae9e8b2f33343d(arg0, arg1, arg2, arg3, arg4) {
    arg0.viewport(arg1, arg2, arg3, arg4);
}
export function __wbg_width_28f5533f1b3b5abc(arg0) {
    const ret = arg0.width;
    return ret;
}
export function __wbg_width_babc5dc7654771b1(arg0) {
    const ret = arg0.width;
    return ret;
}
export function __wbindgen_generic_0000000000000001(arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [F64], shim_idx: 27, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
    const ret = makeMutClosure(arg0, arg1, wasm_bindgen_8fec0eb4ec85f090___convert__closures_____invoke___f64______true_);
    return ret;
}
export function __wbindgen_generic_0000000000000002(arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("Event")], shim_idx: 23, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
    const ret = makeMutClosure(arg0, arg1, wasm_bindgen_8fec0eb4ec85f090___convert__closures_____invoke___web_sys_598db7864d9dd39b___features__gen_PointerEvent__PointerEvent______true_);
    return ret;
}
export function __wbindgen_generic_0000000000000003(arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("KeyboardEvent")], shim_idx: 23, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
    const ret = makeMutClosure(arg0, arg1, wasm_bindgen_8fec0eb4ec85f090___convert__closures_____invoke___web_sys_598db7864d9dd39b___features__gen_PointerEvent__PointerEvent______true__8);
    return ret;
}
export function __wbindgen_generic_0000000000000004(arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("PointerEvent")], shim_idx: 23, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
    const ret = makeMutClosure(arg0, arg1, wasm_bindgen_8fec0eb4ec85f090___convert__closures_____invoke___web_sys_598db7864d9dd39b___features__gen_PointerEvent__PointerEvent______true__9);
    return ret;
}
export function __wbindgen_generic_0000000000000005(arg0, arg1) {
    // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [], shim_idx: 29, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
    const ret = makeMutClosure(arg0, arg1, wasm_bindgen_8fec0eb4ec85f090___convert__closures_____invoke_______true_);
    return ret;
}
export function __wbindgen_generic_0000000000000006(arg0, arg1) {
    // Cast intrinsic for `Ref(Slice(F32)) -> NamedExternref("Float32Array")`.
    const ret = getArrayF32FromWasm0(arg0, arg1);
    return ret;
}
export function __wbindgen_generic_0000000000000007(arg0, arg1) {
    // Cast intrinsic for `Ref(String) -> Externref`.
    const ret = getStringFromWasm0(arg0, arg1);
    return ret;
}
export function __wbindgen_init_externref_table() {
    const table = wasm.__wbindgen_externrefs;
    table.set(0, undefined);
    table.set(1024, undefined);
    table.set(1025, null);
    table.set(1026, true);
    table.set(1027, false);
}
function wasm_bindgen_8fec0eb4ec85f090___convert__closures_____invoke_______true_(arg0, arg1) {
    wasm.wasm_bindgen_8fec0eb4ec85f090___convert__closures_____invoke_______true_(arg0, arg1);
}

function wasm_bindgen_8fec0eb4ec85f090___convert__closures_____invoke___web_sys_598db7864d9dd39b___features__gen_PointerEvent__PointerEvent______true_(arg0, arg1, arg2) {
    wasm.wasm_bindgen_8fec0eb4ec85f090___convert__closures_____invoke___web_sys_598db7864d9dd39b___features__gen_PointerEvent__PointerEvent______true_(arg0, arg1, arg2);
}

function wasm_bindgen_8fec0eb4ec85f090___convert__closures_____invoke___web_sys_598db7864d9dd39b___features__gen_PointerEvent__PointerEvent______true__8(arg0, arg1, arg2) {
    wasm.wasm_bindgen_8fec0eb4ec85f090___convert__closures_____invoke___web_sys_598db7864d9dd39b___features__gen_PointerEvent__PointerEvent______true__8(arg0, arg1, arg2);
}

function wasm_bindgen_8fec0eb4ec85f090___convert__closures_____invoke___web_sys_598db7864d9dd39b___features__gen_PointerEvent__PointerEvent______true__9(arg0, arg1, arg2) {
    wasm.wasm_bindgen_8fec0eb4ec85f090___convert__closures_____invoke___web_sys_598db7864d9dd39b___features__gen_PointerEvent__PointerEvent______true__9(arg0, arg1, arg2);
}

function wasm_bindgen_8fec0eb4ec85f090___convert__closures_____invoke___f64______true_(arg0, arg1, arg2) {
    wasm.wasm_bindgen_8fec0eb4ec85f090___convert__closures_____invoke___f64______true_(arg0, arg1, arg2);
}

function addToExternrefTable0(obj) {
    const idx = wasm.__externref_table_alloc();
    wasm.__wbindgen_externrefs.set(idx, obj);
    return idx;
}

const CLOSURE_DTORS = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(state => wasm.__wbindgen_destroy_closure(state.a, state.b));

function debugString(val) {
    switch (typeof val) {
        // primitive types
        case 'number':
        case 'boolean':
        case 'undefined':
        return `${val}`;
        case 'string':
        return JSON.stringify(val);
        case 'bigint':
        return `${val}n`;
        case 'symbol':
        return val.description !== undefined
            ? `Symbol(${val.description})`
            : 'Symbol';
        case 'function':
        return typeof val.name === 'string' && val.name !== ''
            ? `Function(${val.name})`
            : 'Function';
        case 'object': {
            if (val === null) {
                return 'null';
            }
            // objects
            if (Array.isArray(val)) {
                return '[' + Array.from(val, debugString).join(', ') + ']';
            }
            // errors
            if (val instanceof Error) {
                return `${val.name}: ${val.message}\n${val.stack}`;
            }

            const toStringOutput = toString.call(val);
            // Test for built-in
            const className = /\[object ([^\]]+)\]/.exec(toStringOutput)?.[1];

            // Failed to match the standard '[object ClassName]'
            if (className === undefined) {
                return toStringOutput;
            }
            if (className === 'Object') {
                // we're a user defined class or Object
                // JSON.stringify avoids problems with cycles, and is generally much
                // easier than looping through ownProperties of `val`.
                try {
                    return 'Object(' + JSON.stringify(val) + ')';
                } catch (_) {
                    return 'Object';
                }
            }
            // TODO we could test for more things here, like `Set`s and `Map`s.
            return className;
        }
        // Per MDN: 'This list of values is exhaustive.'
        // https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/typeof#description
    }
}

function getArrayF32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getFloat32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}

let cachedDataViewMemory0 = null;
function getDataViewMemory0() {
    if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer.detached === true || (cachedDataViewMemory0.buffer.detached === undefined && cachedDataViewMemory0.buffer !== wasm.memory.buffer)) {
        cachedDataViewMemory0 = new DataView(wasm.memory.buffer);
    }
    return cachedDataViewMemory0;
}

let cachedFloat32ArrayMemory0 = null;
function getFloat32ArrayMemory0() {
    if (cachedFloat32ArrayMemory0 === null || cachedFloat32ArrayMemory0.byteLength === 0) {
        cachedFloat32ArrayMemory0 = new Float32Array(wasm.memory.buffer);
    }
    return cachedFloat32ArrayMemory0;
}

function getStringFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function handleError(f, args) {
    try {
        return f.apply(this, args);
    } catch (e) {
        const idx = addToExternrefTable0(e);
        wasm.__wbindgen_exn_store(idx);
    }
}

function isLikeNone(x) {
    return x === undefined || x === null;
}

function makeMutClosure(arg0, arg1, f) {
    const state = { a: arg0, b: arg1, cnt: 1 };
    const real = (...args) => {

        // First up with a closure we increment the internal reference
        // count. This ensures that the Rust closure environment won't
        // be deallocated while we're invoking it.
        state.cnt++;
        const a = state.a;
        state.a = 0;
        try {
            return f(a, state.b, ...args);
        } finally {
            state.a = a;
            real._wbg_cb_unref();
        }
    };
    real._wbg_cb_unref = () => {
        if (--state.cnt === 0) {
            wasm.__wbindgen_destroy_closure(state.a, state.b);
            state.a = 0;
            CLOSURE_DTORS.unregister(state);
        }
    };
    CLOSURE_DTORS.register(real, state, state);
    return real;
}

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

function takeFromExternrefTable0(idx) {
    const value = wasm.__wbindgen_externrefs.get(idx);
    wasm.__externref_table_dealloc(idx);
    return value;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(bytes) {
    numBytesDecoded += bytes.length;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
        cachedTextDecoder.decode();
        numBytesDecoded = bytes.length;
    }
    return cachedTextDecoder.decode(bytes);
}

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;


let wasm;
export function __wbg_set_wasm(val) {
    wasm = val;
}
