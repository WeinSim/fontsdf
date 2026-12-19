#version 460 core

// x and y in range -1.0 to 1.0
in vec2 position;

out vec2 uv;

uniform vec2 screenSize;

uniform mat3 invModelMatrix;

void main(void) {
    gl_Position = vec4(position, 0.0, 1.0);
    float ar = screenSize.x / screenSize.y;
    // uv = vec2(position.x * ar, position.y);
    uv = (invModelMatrix * vec3(position.x * ar, position.y, 1.0)).xy;
}
