// LyraLine synthwave: an animated sunset behind your terminal (Ghostty).
//   custom-shader = <this file>
//   custom-shader-animation = always
// Only pixels that match the terminal background are replaced, so text and
// colours stay exactly as they are. Theme colours are filled in by
// `lyraline setup-terminal ghostty --write`.

const vec3 BG      = vec3(@BG@);
const vec3 NIGHT   = vec3(@NIGHT@);
const vec3 PURPLE  = vec3(@PURPLE@);
const vec3 PINK    = vec3(@PINK@);
const vec3 WARM    = vec3(@WARM@);
const vec3 GOLD    = vec3(@GOLD@);
const vec3 CYAN    = vec3(@CYAN@);
const float DIM    = @DIM@;   // how strongly the scene shows through (0..1)
const float HORIZON = 0.30;   // from the bottom

float hash(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

vec3 scene(vec2 frag, vec2 res, float t) {
    vec2 uv = frag / res;                 // 0..1, y up
    float aspect = res.x / res.y;
    vec3 col;
    if (uv.y > HORIZON) {
        float h = (uv.y - HORIZON) / (1.0 - HORIZON); // 0 at horizon, 1 at top
        col = mix(mix(WARM, PINK, smoothstep(0.0, 0.08, h)), PURPLE * 0.65, smoothstep(0.08, 0.45, h));
        col = mix(col, NIGHT, smoothstep(0.45, 1.0, h));
        // Twinkling stars.
        vec2 cell = floor(frag / 3.0);
        float s = hash(cell);
        if (s > 0.996 && h > 0.35) {
            col += vec3(0.6 + 0.4 * sin(t * (1.5 + s * 3.0) + s * 40.0)) * 0.7;
        }
        // Sun with scrolling stripes in its lower half.
        vec2 sc = vec2(0.68 * aspect, HORIZON + 0.20);
        vec2 p = vec2(uv.x * aspect, uv.y);
        float r = 0.19;
        float d = length(p - sc);
        col = mix(col, PINK, (1.0 - smoothstep(r * 0.8, r * 2.3, d)) * 0.35);
        float v = (sc.y + r - uv.y) / (2.0 * r); // 0 top of sun, 1 bottom
        float disc = 1.0 - smoothstep(r - 0.002, r + 0.002, d);
        float cut = 0.0;
        if (v > 0.5) {
            float k = (v - 0.5) / 0.5;
            float ph = fract(k / 0.11 - t * 0.35);
            cut = 1.0 - step(0.15 + k * 0.5, ph);
        }
        vec3 sun = mix(mix(GOLD, WARM, smoothstep(0.25, 0.6, v)), PINK, smoothstep(0.6, 1.0, v));
        col = mix(col, sun, disc * (1.0 - cut));
    } else {
        // Grid floor flowing towards the viewer.
        float depth = (HORIZON - uv.y) / HORIZON;   // 0 horizon, 1 bottom
        float z = 1.0 / (depth + 0.02);
        float row = fract(z * 1.6 - t * 0.9);
        float lane = abs(fract((uv.x - 0.68) * aspect / (HORIZON - uv.y + 0.001) * 0.45) - 0.5);
        float rl = 1.0 - smoothstep(0.0, 0.08 / (z * 0.08 + 0.4), min(row, 1.0 - row));
        float ll = 1.0 - smoothstep(0.0, 0.02 * (1.0 + depth), 0.5 - lane);
        float far = smoothstep(0.03, 0.25, depth);
        col = mix(NIGHT * 0.6, PURPLE * 0.35, 1.0 - depth);
        col = mix(col, CYAN, max(rl, ll) * far * 0.85);
        col = mix(col, PINK, (1.0 - smoothstep(0.0, 0.18, depth)) * 0.35);
    }
    // Horizon glow, gently pulsing.
    float hd = abs(uv.y - HORIZON);
    col = mix(col, PINK, (1.0 - smoothstep(0.0, 0.03, hd)) * (0.3 + 0.08 * sin(t * 1.3)));
    col = mix(col, vec3(1.0), (1.0 - smoothstep(0.0, 0.003, hd)) * 0.5);
    return col;
}

void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    vec4 term = texture(iChannel0, uv);
    // How much this pixel is plain background (1) vs text/colour (0).
    float isBg = 1.0 - smoothstep(0.015, 0.06, distance(term.rgb, BG));
    vec3 sc = scene(fragCoord, iResolution.xy, iTime);
    // Keep the left side calmer, where most text lives.
    float calm = mix(0.55, 1.0, smoothstep(0.15, 0.75, uv.x));
    vec3 bg = mix(BG, sc, DIM * calm);
    // Faint drifting scanlines.
    bg *= 0.96 + 0.04 * sin((fragCoord.y + iTime * 20.0) * 1.5);
    fragColor = vec4(mix(term.rgb, bg, isBg), term.a);
}
