// Fork: one frame of a popup growing out of its trigger, drawn over the frame from the two kept: without it and with it.
#include "shaders.hlsl"

cbuffer MorphParams: register(b2) {
    float4 mo_reach; // origin and size, as the boxes below; device pixels
    float4 mo_root;
    float4 mo_popup;
    float4 mo_drop;
    float mo_root_radius;
    float mo_popup_radius;
    float mo_drop_radius;
    float mo_blend;
    float4 mo_glow;
    float mo_fill;
    float mo_reveal;
    float mo_heat;
    float mo_settle;
    float mo_scale;
    float mo_bend; // under 0: not a funnel
    float mo_pull;
    float mo_pad2;
    float4 mo_kept; // the part of the frame the two below hold
};

Texture2D<float4> t_under: register(t6);
Texture2D<float4> t_over: register(t7);

float4 morph_vertex(uint id: SV_VertexID): SV_Position {
    float2 unit = float2(float(id & 1u), 0.5 * float(id & 2u));
    return to_device_position_impl(mo_reach.xy + unit * mo_reach.zw);
}

float4 mo_tap(Texture2D<float4> frame, float2 at) {
    at = clamp(at, mo_reach.xy + 0.5, mo_reach.xy + mo_reach.zw - 0.5);
    return frame.SampleLevel(s_sprite, (at - mo_kept.xy) / mo_kept.zw, 0);
}

float mo_box(float2 at, float4 box, float radius) {
    float2 half_size = box.zw * 0.5;
    radius = min(radius, min(half_size.x, half_size.y));
    float2 q = abs(at - box.xy - half_size) - half_size + radius;
    return length(max(q, 0.)) + min(max(q.x, q.y), 0.) - radius;
}

// The drop and the root as one liquid: a smooth minimum pulls a neck between them.
float mo_shape(float2 at) {
    float drop = mo_box(at, mo_drop, mo_drop_radius);
    if (mo_blend < 0.5) return drop;
    float root = mo_box(at, mo_root, mo_root_radius);
    float h = max(mo_blend - abs(drop - root), 0.) / mo_blend;
    return min(drop, root) - h * h * mo_blend * 0.25;
}

// The popup, blurred by `radius`: a spiral of taps.
float4 mo_focus(float2 at, float radius, float2 low, float2 high) {
    float4 sum = mo_tap(t_over, clamp(at, low, high));
    if (radius < 0.3) return sum;
    static const int TAPS = 28;
    float2x2 turn = float2x2(-0.7374, -0.6755, 0.6755, -0.7374);
    float2 way = float2(1., 0.);
    float total = 1.;
    [loop]
    for (int i = 1; i <= TAPS; i++) {
        way = mul(turn, way);
        float far = sqrt(float(i) / float(TAPS));
        float w = exp(-2. * far * far);
        sum += mo_tap(t_over, clamp(at + way * far * radius, low, high)) * w;
        total += w;
    }
    return sum / total;
}

// `page` under what the popup painted past its box, its shadow or snow, at `past` on its own picture, `kept` of it.
float4 mo_beyond(float4 page, float2 past, float kept) {
    // Past what was kept there is nothing: the nearest tap could be the popup's own.
    kept *= all(past >= mo_reach.xy && past <= mo_reach.xy + mo_reach.zw);
    float4 with = mo_tap(t_over, past);
    float4 without = mo_tap(t_under, past);
    page = page * lerp(1., min((with + 0.002) / (without + 0.002), 1.), kept) + max(with - without, 0.) * kept;
    // Premultiplied: snow over a clear part of the window covers it.
    page.a = max(page.a, max(page.r, max(page.g, page.b)));
    return page;
}

// How deep the popup's edge, its outline, is kept as it is, not stretched with the content; logical pixels.
static const float MO_EDGE = 3.;

// The place on the popup's own picture for `at`, `d` from the drop's edge: as far from the popup's edge, at the same side
// or corner of it.
float2 mo_dress(float2 at, float d) {
    float edge = MO_EDGE * mo_scale;
    float corner = max(min(mo_drop_radius, min(mo_drop.z, mo_drop.w) * 0.5), edge);
    float own = max(min(mo_popup_radius, min(mo_popup.z, mo_popup.w) * 0.5), edge);
    float2 low = mo_drop.xy + corner;
    float2 high = max(mo_drop.xy + mo_drop.zw - corner, low);
    float2 along = saturate((at - low) / max(high - low, 1e-3));
    float2 out_of = at - clamp(at, low, high);
    float2 way = out_of / max(length(out_of), 1e-4);
    // A square corner is as deep along both sides, not along the ray.
    float square = max(max(abs(way.x), abs(way.y)), 1e-4);
    float reach = (own + d) / lerp(square, 1., saturate(mo_popup_radius / edge));
    return lerp(mo_popup.xy + own, mo_popup.xy + mo_popup.zw - own, along) + way * reach;
}

// Outside: the page, drawn in toward the edge as by surface tension, under the drop's shadow.
float4 mo_outside(float2 at, float d, float2 normal) {
    float px = mo_scale;
    float near = exp(-max(d, 0.) / (9. * px));
    float4 page = mo_tap(t_under, at - normal * near * 7. * px * mo_heat);
    float below = mo_shape(at - float2(0., 10. * px));
    // What the popup draws past its box (its shadow, snow on its top) grows on the drop as its side straightens.
    float straight = mo_drop.z - 2. * min(mo_drop_radius, min(mo_drop.z, mo_drop.w) * 0.5);
    float worn = saturate(straight / max(mo_popup.z - 2. * mo_popup_radius, 1.));
    page.rgb *= 1. - 0.42 * mo_fill * (1. - worn) * exp(-max(below, 0.) / (15. * px));
    return mo_beyond(page, mo_dress(at, max(d, 0.5) / max(worn, 0.02)), mo_fill);
}

float4 mo_inside(float2 at, float d, float2 normal) {
    float px = mo_scale;
    // As glass: a bevel bends the page, red least and blue most.
    float bevel = saturate(1. + d / (20. * px));
    float2 bend = normal * bevel * bevel * 16. * px * mo_heat;
    float4 glass = mo_tap(t_under, at - bend);
    float4 red = mo_tap(t_under, at - bend * 0.8);
    float4 blue = mo_tap(t_under, at - bend * 1.25);
    // Premultiplied: no channel over the alpha, or a transparent window glows.
    glass = float4(red.r, glass.g, blue.b, max(glass.a, max(red.a, blue.a)));
    glass.rgb = glass.rgb * (1. - 0.1 * mo_heat) + mo_glow.rgb * 0.08 * mo_heat * glass.a;

    // As the popup's face: its content stretched over the drop, coming into focus row by row.
    float2 u = (at - mo_drop.xy) / max(mo_drop.zw, 1.);
    float2 inset = min(MO_EDGE * px, mo_popup.zw * 0.25);
    float2 low = mo_popup.xy + inset;
    float2 high = mo_popup.xy + mo_popup.zw - inset;
    float2 from = mo_popup.xy + u * mo_popup.zw - normal * bevel * bevel * bevel * 14. * px * mo_heat;
    float nearest = saturate((mo_root.y + mo_root.w * 0.5 - mo_popup.y) / max(mo_popup.w, 1.));
    float row = saturate(abs(u.y - nearest) / max(nearest, 1. - nearest));
    float focus = smoothstep(0., 1., saturate(mo_reveal * 1.7 - row * 0.7));
    float4 plain = mo_tap(t_over, clamp(float2(low.x, from.y), low, high));
    // A row still out of focus is only plain.
    float blur = focus > 0. ? (1. - focus) * 13. * px : 0.;
    float4 face = lerp(plain, mo_focus(from, blur, low, high), smoothstep(0., 0.6, focus));
    float4 edge = mo_tap(t_over, mo_dress(at, min(d, -0.5)));
    face = lerp(edge, face, smoothstep(MO_EDGE * px - 1., MO_EDGE * px, -d));

    // What still sits on the root stays glass, for what is under it to show.
    float apart = mo_blend < 0.5 ? 1. : smoothstep(-5. * px, 7. * px, mo_box(at, mo_root, mo_root_radius));
    return lerp(glass, face, mo_fill * apart);
}

#include "funnel.hlsl"

float4 morph_fragment(float4 position: SV_Position): SV_Target {
    float2 at = position.xy;
    [branch]
    if (mo_bend >= 0.) return saturate(funnel_fragment(at));
    float4 done = mo_tap(t_over, at);
    if (mo_settle >= 1.) return done;

    float d = mo_shape(at);
    float2 normal = float2(mo_shape(at + float2(1., 0.)) - mo_shape(at - float2(1., 0.)),
                           mo_shape(at + float2(0., 1.)) - mo_shape(at - float2(0., 1.)));
    normal /= max(length(normal), 1e-4);

    // A pixel pays for the side it is on; the edge, a pixel wide, is of both.
    float4 page = 0.;
    [branch]
    if (d > -0.5) page = mo_outside(at, d, normal);
    float4 body = 0.;
    [branch]
    if (d < 0.5) body = mo_inside(at, d, normal);
    float4 drawn = lerp(page, body, saturate(0.5 - d));
    return lerp(saturate(drawn), done, mo_settle);
}
