#version 460 core

in vec2 uv;

out vec4 outColor;

uniform int method;
uniform int numIterations;

float dot2( vec2 v ) { return dot(v,v); }

float map(float x, float xmin, float xmax, float ymin, float ymax) {
    return (x - xmin) / (xmax - xmin) * (ymax - ymin) + ymin;
}

float sdBezier(vec2 x, vec2 p0, vec2 p1, vec2 p2);

void main(void) {
    vec2 A = vec2(0, -0.8);
    vec2 B = vec2(2.5, 0);
    vec2 C = vec2(0, 0.8);
    // vec2 outQ = vec2(0, 0);
    float dist;
    if (method == 0) {
        dist = sdBezier(uv, A, B, C);
    } else {
        dist = distance(uv, vec2(0.0, 0.0)) - 0.4;
    }
    if (abs(dist) < 0.001) {
        outColor = vec4(1, 1, 1, 1);
    } else {
        // vec3 baseColor = dist > 0 ? vec3(1, 0, 0) : vec3(0, 0, 1);
        vec3 baseColor = vec3(0.5, 0.8, 1.0);
        // float brightness = abs(dist);
        float scale = 0.1;
        float min_brightness = 0.3;
        float max_brightness = 1.0;
        float brightness = map(cos(dist / scale * 2 * 3.1415), -1, 1, min_brightness, max_brightness);
        outColor = vec4(baseColor * brightness, 1);
    }
}

float pol4(float x, float a, float b, float c, float d, float e) {
    return x * (x * (x * (x * a + b) + c) + d) + e;
}

float pol3(float x, float a, float b, float c, float d) {
    return x * (x * (x * a + b) + c) + d;
}

float pol2(float x, float a, float b, float c) {
    return x * (x * a + b) + c;
}

float newton3(int N, float x0, float a, float b, float c, float d) {
    float x = x0;
    for (int i = 0; i < N; i++) {
        float value = pol3(x, a, b, c, d);
        float derivative = pol2(x, 3 * a, 2 * b, c);
        if (abs(derivative) < 1e-3) {
            return x;
        }
        x -= value / derivative;
    }
    return x;
}

// signed distance to a quadratic bezier
float sdBezier(vec2 x, vec2 p0, vec2 p1, vec2 p2) { 
    x -= p0;
    p1 -= p0;
    p2 -= p0;

    float a = dot2(x);
    float b = dot2(p1);
    float c = dot2(p2);
    float d = dot(x, p1);
    float e = dot(x, p2);
    float f = dot(p1, p2);

    float A = 4 * b +  c - 4 * f;
    float B = -8 * b + 4 * f;
    float C = 4 * b + 4 * d - 2 * e;
    float D = -4 * d;
    float E = a;

    float dSq0 = pol4(0, A, B, C, D, E);
    float dSq1 = pol4(1, A, B, C, D, E);

    // newton iteration: t -> t - f(t) / f'(t)

    int N = 10;
    float minDSq = -1;
    for (int i = 0; i <= N; i++) {
        float t0 = float(i) / N;
        // for N = 10, anything above 3 doesn't make a difference
        // even the change from 2 to 3 is only visible extremely close to the curve
        float t = newton3(numIterations, t0, 4 * A, 3 * B, 2 * C, D);
        if (t < 0 || t > 1 || t != t) {
            continue;
        }
        float dSq = pol4(t, A, B, C, D, E);
        minDSq = minDSq < 0 ? dSq : min(minDSq, dSq);
    }
    return sqrt(min(min(minDSq, dSq0), dSq1));
}
