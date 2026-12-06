#version 300 es
in vec2 a_position; // unit quad, 0..1, y down
uniform mat4 u_model;
uniform mat4 u_view;
uniform mat4 u_projection;
out vec2 v_uv;

void main() {
    v_uv = a_position;
    gl_Position = u_projection * u_view * u_model * vec4(a_position, 0.0, 1.0);
}
