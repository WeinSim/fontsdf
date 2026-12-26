#version 460 core

in vec2 uv;

out vec4 outColor;

uniform int method;
uniform int numIterations;
uniform int numSamples;

float dot2( vec2 v ) { return dot(v,v); }
float cro( vec2 a, vec2 b ) { return a.x*b.y-a.y*b.x; }
float cos_acos_3( float x ) { x=sqrt(0.5+0.5*x); return x*(x*(x*(x*-0.008972+0.039071)-0.107074)+0.576975)+0.5; } // https://www.shadertoy.com/view/WltSD7

float map(float x, float xmin, float xmax, float ymin, float ymax) {
    return (x - xmin) / (xmax - xmin) * (ymax - ymin) + ymin;
}

float quadBezierSDF(vec2 x, vec2 p0, vec2 p1, vec2 p2);

float sdBezier( in vec2 pos, in vec2 A, in vec2 B, in vec2 C, out vec2 outQ );

void main(void) {
    vec2 A = vec2(0, -0.8);
    vec2 B = vec2(2.5, 0);
    vec2 C = vec2(0, 0.8);
    vec2 outQ = vec2(0, 0);
    float dist;
    if (method == 0) {
        dist = sdBezier(uv, A, B, C, outQ);
    } else {
        dist = quadBezierSDF(uv, A, B, C);
        // dist = distance(uv, vec2(0.0, 0.0)) - 0.4;
    }
    if (abs(dist) < 0.001) {
        outColor = vec4(1, 1, 1, 1);
    } else {
        vec3 baseColor = dist < 0 ? vec3(1.0, 0.5, 0.3) : vec3(0.3, 0.5, 1.0);
        // float brightness = abs(dist);
        // float freq_scale = 0.01;
        float freq_scale = 0.5;
        float decay_scale = 5;
        float min_brightness = 0.3;
        float max_brightness = 1.0;
        float brightness = cos(dist / freq_scale * 2 * 3.1415926535) * exp(-abs(dist) / decay_scale);
        float normalized_brightness = map(brightness, -1, 1, min_brightness, max_brightness);
        outColor = vec4(baseColor * normalized_brightness, 1);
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
        if (abs(derivative) < 1e-6) {
            return x;
        }
        // newton iteration: x -> x - f(f) / f'(x)
        x -= value / derivative;
    }
    return x;
}

float quadBezierSDF(vec2 x, vec2 p0, vec2 p1, vec2 p2) { 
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
    float dSqEdge = min(dSq0, dSq1);

    float minDSq = -1;
    for (int i = 0; i <= numSamples; i++) {
        float t0 = float(i) / numSamples;
        // for N = 10, anything above 3 doesn't make a difference
        // even the change from 2 to 3 is only visible extremely close to the curve
        float t = newton3(numIterations, t0, 4 * A, 3 * B, 2 * C, D);
        if (t >= 0 && t <= 1) {
            float dSq = pol4(t, A, B, C, D, E);
            minDSq = minDSq < 0 ? dSq : min(minDSq, dSq);
        }
    }
    return sqrt(minDSq < 0 ? dSqEdge : min(dSqEdge, minDSq));
}

// source: https://www.shadertoy.com/view/MlKcDD

// signed distance to a quadratic bezier
float sdBezier( in vec2 pos, in vec2 A, in vec2 B, in vec2 C, out vec2 outQ )
{    
    vec2 a = B - A;
    vec2 b = A - 2.0*B + C;
    vec2 c = a * 2.0;
    vec2 d = A - pos;

    // cubic to be solved (kx*=3 and ky*=3)
    float kk = 1.0/dot(b,b);
    float kx = kk * dot(a,b);
    float ky = kk * (2.0*dot(a,a)+dot(d,b))/3.0;
    float kz = kk * dot(d,a);      

    float res = 0.0;
    float sgn = 0.0;

    float p  = ky - kx*kx;
    float q  = kx*(2.0*kx*kx - 3.0*ky) + kz;
    float p3 = p*p*p;
    float q2 = q*q;
    float h  = q2 + 4.0*p3;


    if( h>=0.0 ) 
    {   // 1 root
        h = sqrt(h);
        
        #if 0
            vec2 x = (vec2(h,-h)-q)/2.0;
            #if 0
            // When p≈0 and p<0, h-q has catastrophic cancelation. So, we do
            // h=√(q²+4p³)=q·√(1+4p³/q²)=q·√(1+w) instead. Now we approximate
            // √ by a linear Taylor expansion into h≈q(1+½w) so that the q's
            // cancel each other in h-q. Expanding and simplifying further we
            // get x=vec2(p³/q,-p³/q-q). And using a second degree Taylor
            // expansion instead: x=vec2(k,-k-q) with k=(1-p³/q²)·p³/q
            if( abs(p)<0.001 )
            {
                float k = p3/q;              // linear approx
              //float k = (1.0-p3/q2)*p3/q;  // quadratic approx 
                x = vec2(k,-k-q);  
            }
            #endif

            vec2 uv = sign(x)*pow(abs(x), vec2(1.0/3.0));
            float t = uv.x + uv.y;
        #else
            h = (q<0.0) ? h : -h; // copysign()
            float x = (h-q)/2.0;
            float v = sign(x)*pow(abs(x),1.0/3.0);
            float t = v - p/v;
        #endif

		// from NinjaKoala - single newton iteration to account for cancellation
        t -= (t*(t*t+3.0*p)+q)/(3.0*t*t+3.0*p);
        
        t = clamp( t-kx, 0.0, 1.0 );
        vec2  w = d+(c+b*t)*t;
        outQ = w + pos;
        res = dot2(w);
    	sgn = cro(c+2.0*b*t,w);
    }
    else 
    {   // 3 roots
        float z = sqrt(-p);
        #if 0
        float v = acos(q/(p*z*2.0))/3.0;
        float m = cos(v);
        float n = sin(v);
        #else
        float m = cos_acos_3( q/(p*z*2.0) );
        float n = sqrt(1.0-m*m);
        #endif
        n *= sqrt(3.0);
        vec3  t = clamp( vec3(m+m,-n-m,n-m)*z-kx, 0.0, 1.0 );
        vec2  qx=d+(c+b*t.x)*t.x; float dx=dot2(qx), sx=cro(a+b*t.x,qx);
        vec2  qy=d+(c+b*t.y)*t.y; float dy=dot2(qy), sy=cro(a+b*t.y,qy);
        if( dx<dy ) {res=dx;sgn=sx;outQ=qx+pos;} else {res=dy;sgn=sy;outQ=qy+pos;}
    }
    
    return sqrt( res )*sign(sgn);
}
