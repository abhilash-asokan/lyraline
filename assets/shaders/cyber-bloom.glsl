// LyraLine cyber-bloom + scanlines for Ghostty (custom-shader = <path>)
// Bright neon pixels bleed a soft glow; a faint CRT scanline sits on top.

void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    vec4 base = texture(iChannel0, uv);
    vec2 px = 1.0 / iResolution.xy;

    vec3 bloom = vec3(0.0);
    for (int x = -3; x <= 3; x++) {
        for (int y = -3; y <= 3; y++) {
            vec2 off = vec2(float(x), float(y)) * px * 2.0;
            vec3 s = texture(iChannel0, uv + off).rgb;
            float luma = dot(s, vec3(0.299, 0.587, 0.114));
            bloom += s * smoothstep(0.55, 1.0, luma);
        }
    }
    bloom /= 49.0;

    float scan = 0.95 + 0.05 * sin(fragCoord.y * 3.14159);
    fragColor = vec4((base.rgb + bloom * 0.85) * scan, base.a);
}
