// Fork: a pane drawn into the button that hides it, or let out of it: its sides bend to the button's, then it slides in.

// Where the pane's left and right sides are, `down` of the way from the button to the pane's far edge.
float2 fu_sides(float down) {
    float wide = lerp(1., smoothstep(0., 1., down), mo_bend);
    return lerp(mo_root.xx + float2(0., mo_root.z), mo_popup.xx + float2(0., mo_popup.z), wide);
}

// The pane's picture at `from`, `scale` its size here: what falls into one pixel is averaged.
float4 fu_face(float2 from, float2 scale) {
    float2 low = mo_popup.xy + 0.5;
    float2 high = mo_popup.xy + mo_popup.zw - 0.5;
    float2 spread = max(1. / max(scale, 0.02) - 1., 0.);
    if (max(spread.x, spread.y) < 0.1) return mo_tap(t_over, clamp(from, low, high));
    static const int TAPS = 12;
    float4 sum = 0.;
    [loop]
    for (int i = 0; i < TAPS; i++) {
        float2 off = float2((float(i) + 0.5) / float(TAPS), frac(float(i) * 0.618034 + 0.5)) - 0.5;
        sum += mo_tap(t_over, clamp(from + off * spread, low, high));
    }
    return sum / float(TAPS);
}

float4 funnel_fragment(float2 at) {
    float mouth = mo_root.y + mo_root.w * 0.5;
    float2 ends = float2(mo_popup.y, mo_popup.y + mo_popup.w) - mouth;
    // The pane is under the button, or over it: `down` is always away from the button.
    bool under = ends.x + ends.y >= 0.;
    if (!under) ends = -ends.yx;
    float down = (at.y - mouth) * (under ? 1. : -1.);
    float last = max(ends.y, 1.);
    // It narrows first, then reaches for the button.
    float near = lerp(ends.x, 0., mo_bend * mo_bend) - 0.5 * last * mo_pull;
    float far = last * (1. - mo_pull);

    float2 sides = fu_sides(saturate(down / last));
    float2 lean = fu_sides(saturate((down + 1.) / last)) - sides;
    float2 size = max(float2(sides.y - sides.x, far - near), 1.);
    float2 u = float2(at.x - sides.x, down - near) / size;
    float across = abs(u.x * 2. - 1.);
    float steep = u.x < 0.5 ? lean.x : lean.y;
    if (!under) u.y = 1. - u.y;
    float2 from = mo_popup.xy + u * mo_popup.zw;
    float2 scale = size / mo_popup.zw;

    float2 half_size = mo_popup.zw * 0.5;
    float2 off = from - mo_popup.xy - half_size;
    float radius = mo_popup_radius * min(1., min(scale.x, scale.y));
    float2 toward = off < 0. ? -1. : 1.;
    float2 q = (abs(off) - half_size) * scale * float2(1. / sqrt(1. + steep * steep), 1.) + radius;
    float d = length(max(q, 0.)) + min(max(q.x, q.y), 0.) - radius;
    // It is gone by the button's middle: from the start, but for a pane that stands over the button.
    float past_mouth = smoothstep(0., mo_root.w * 0.5, down);
    float shaded = lerp(1., past_mouth, mo_bend);
    float seen = ends.x >= mo_root.w * 0.5 ? past_mouth : shaded;

    float4 page = mo_tap(t_under, at);
    [branch]
    if (d > -0.5) {
        // The pane's shadow narrows with it: what it painted past its box, by the same way.
        float2 least = half_size + 1.;
        float2 past = max(abs(off), q.x > q.y ? float2(least.x, 0.) : float2(0., least.y));
        page = mo_beyond(page, mo_popup.xy + half_size + toward * past, shaded * (1. - mo_pull));
    }
    if (d >= 0.5) return page;
    float4 face = fu_face(from, scale);
    // Its outline keeps its width, however narrow the pane is.
    float2 rim = q.x > q.y ? float2(half_size.x + d, abs(off.y)) : float2(abs(off.x), half_size.y + d);
    float4 edge = mo_tap(t_over, mo_popup.xy + half_size + toward * min(rim, half_size - 0.5));
    face = lerp(edge, face, smoothstep(1.5 * mo_scale, 2.5 * mo_scale, -d));
    // Drawn together it curls: its sides turn away from the light.
    face.rgb *= 1. - 0.45 * saturate(1. - scale.x) * across * across * across;
    return lerp(page, face, saturate(0.5 - d) * seen);
}
