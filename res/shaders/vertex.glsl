#version 460 core

// x and y in range -1.0 to 1.0
in vec2 in_position;

out vec2 uv;

uniform vec2 size;
uniform vec2 position;

uniform vec2 screenSize;

uniform mat3 cameraMatrix;
const mat3 viewMatrix = transpose(mat3(
    vec3(2.0, 0.0, -1.0),
    vec3(0.0, -2.0, 1.0),
    vec3(0.0, 0.0, 1.0)
));

void main(void) {
    // gl_Position = vec4(viewMatrix * (vec3(1000, 1000, 1) * vec3(position, 1.0) / vec3(screenSize, 1.0)), 1.0);
    vec2 base_pos = size * in_position + position;
    gl_Position = vec4(viewMatrix * (cameraMatrix * vec3(base_pos, 1.0) / vec3(screenSize, 1.0)), 1.0);
    uv = in_position;
}
