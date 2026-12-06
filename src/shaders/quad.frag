#version 300 es
precision mediump float;

in vec2 v_uv;
uniform int u_mode;            // 0 = rectangle, 1 = circle, 2 = text
uniform vec2 u_size;           // shape size in local units
uniform bool u_fill;
uniform float u_outline_width; // local units, drawn inside the edge
uniform vec3 u_outline_color;
uniform float u_opacity;
uniform sampler2D u_texture;
out vec4 out_color;         // premultiplied alpha

// Anti-aliased coverage from a signed distance (negative = inside).
float coverage(float d, float aa) {
    return clamp(0.5 - d / aa, 0.0, 1.0);
}

void main() {
    if (u_mode == 2) {
        out_color = texture(u_texture, v_uv) * u_opacity;
        return;
    }

    vec2 p = v_uv * u_size;
    vec2 half_size = u_size * 0.5;
    float d;
    if (u_mode == 1) {
        d = length(p - half_size) - half_size.x;
    } else {
        vec2 q = abs(p - half_size) - half_size;
        d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0);
    }

    float aa = max(fwidth(d), 1e-4);
    float inside = coverage(d, aa);
    float inner = coverage(d + u_outline_width, aa);
    float ring = inside - inner;
    float fill = u_fill ? inner : 0.0;

    vec3 rgb = vec3(1.0) * fill + u_outline_color * ring;
    out_color = vec4(rgb, fill + ring) * u_opacity;
}
