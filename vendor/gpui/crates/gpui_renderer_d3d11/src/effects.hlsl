// Fork: procedural layers, one draw each: the vertex shader places every instance from its index and the effect clock.
#include "shaders.hlsl"

cbuffer EffectParams: register(b2) {
    Bounds fx_bounds;
    Bounds fx_mask;
    float4 fx_params; // each kind's own, logical pixels
    float2 fx_pointer; // device pixels, eased
    float2 fx_wind;    // what the pointer stirs up, device pixels
    float fx_time;
    float fx_opacity;
    float fx_scale; // device pixels in a logical one
    uint fx_kind;
};

static const uint FX_SKY = 0u;
static const uint FX_SNOW = 1u;
static const uint FX_CAP = 2u;
static const uint FX_GARLAND = 3u;

struct EffectVertex {
    float4 position: SV_Position;
    float2 at: TEXCOORD0; // device pixels, from the instance's own origin
    // One value an instance, but for the sky's.
    float4 a: TEXCOORD1;
    float4 b: TEXCOORD2;
    nointerpolation float4 tint: TEXCOORD3;
};

uint fx_pcg(uint v) {
    uint s = v * 747796405u + 2891336453u;
    uint w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return (w >> 22u) ^ w;
}

float4 fx_rand4(uint seed) {
    uint a = fx_pcg(seed);
    uint b = fx_pcg(a);
    uint c = fx_pcg(b);
    uint d = fx_pcg(c);
    return float4(uint4(a, b, c, d) >> 8u) / 16777216.;
}

float fx_cell(int2 at) {
    return float(fx_pcg(uint(at.x) + fx_pcg(uint(at.y))) >> 8u) / 16777216.;
}

float fx_noise(float2 p) {
    int2 cell = int2(floor(p));
    float2 f = frac(p);
    f = f * f * f * (f * (f * 6. - 15.) + 10.);
    return lerp(lerp(fx_cell(cell), fx_cell(cell + int2(1, 0)), f.x),
                lerp(fx_cell(cell + int2(0, 1)), fx_cell(cell + int2(1, 1)), f.x), f.y);
}

// ---------------------------------------------------------------- snowfall

static const float3 FLAKE = float3(0.93, 0.965, 1.);
static const float3 LAMPLIGHT = float3(1., 0.80, 0.50);
static const float LAMPLIGHT_REACH = 34.;

// params: seed, the part of the height by which it is gone (0 never), how far down the lamps are (0 none)
void fx_snow_vertex(uint id, float2 unit, out Bounds box, out float2 at, out float4 a, out float4 b, out float4 tint) {
    uint seed = id * 2u + uint(fx_params.x) * 7919u;
    float4 r = fx_rand4(seed);
    float4 q = fx_rand4(seed + 1u);
    float s = fx_scale;

    // Depth: most flakes are far, small and slow; a few are crystals; a very few are too close to be sharp.
    float pick = r.w;
    float shape = 0.;
    float radius, alpha, z;
    if (pick < 0.045) {
        shape = 1.;
        z = 0.55 + 0.3 * q.x;
        radius = lerp(4.5, 9.5, q.x);
        alpha = lerp(0.55, 0.9, q.y);
    } else if (pick < 0.045 + 0.012) {
        shape = 2.;
        z = 1.;
        radius = lerp(12., 30., q.x);
        alpha = lerp(0.10, 0.20, q.y);
    } else {
        z = q.x * q.x * q.x;
        radius = lerp(0.8, 3.4, z);
        alpha = lerp(0.34, 0.92, sqrt(z)) * lerp(0.7, 1., q.y);
    }
    float speed = lerp(17., 74., z) * lerp(0.85, 1.15, q.z);
    float t = fx_time;
    float margin = 44.;
    float2 area = fx_bounds.size / s + 2. * margin;

    // Gusts as an offset, so a stopped clock stops them too.
    float gust = 9. * t + 46. * sin(t * 0.13) + 21. * sin(t * 0.31 + 1.7) + 7. * sin(t * 0.83 + 0.4);
    float2 p;
    p.x = frac(r.x + gust * (0.35 + 0.9 * z) / area.x) * area.x;
    p.y = frac(r.y + t * speed / area.y) * area.y;
    p.x += sin(t * lerp(0.35, 1.05, q.w) + r.z * 6.2832) * lerp(4., 17., z);
    p -= margin;

    float2 to = p - (fx_pointer - fx_bounds.origin) / s;
    float close = exp(-dot(to, to) / (2. * 95. * 95.));
    p += (fx_wind / s) * close * lerp(0.35, 1.1, z);

    float down = p.y / (area.y - 2. * margin);
    if (fx_params.y > 0.) {
        alpha *= 1. - smoothstep(fx_params.y * 0.35, fx_params.y, down);
    }
    float lit = fx_params.z > 0. ? exp(-abs(p.y - fx_params.z) / LAMPLIGHT_REACH) : 0.;
    tint = float4(lerp(FLAKE, LAMPLIGHT, 0.75 * lit), saturate(alpha * (1. + 0.5 * lit)));

    float grown = radius * (shape == 0. ? 1.9 : 1.08);
    box.origin = fx_bounds.origin + (p - grown) * s;
    box.size = 2. * grown * s;
    at = (unit * 2. - 1.) * grown * s;
    float turn = r.z * 6.2832 + t * lerp(-0.5, 0.5, q.w);
    a = float4(radius * s, shape, sin(turn), cos(turn));
    b = q;
}

float fx_branch(float2 s, float from, float reach, float width) {
    float2 q = s - float2(from, 0.);
    float along = clamp(q.x * 0.5 + q.y * 0.8660254, 0., reach);
    return length(q - along * float2(0.5, 0.8660254)) - width;
}

// A dendrite in a unit circle, its six arms folded onto one.
float fx_crystal(float2 p, float4 q) {
    float sector = 1.0471976;
    float angle = atan2(p.y, p.x);
    angle = abs(frac(angle / sector + 0.5) - 0.5) * sector;
    float2 s = length(p) * float2(cos(angle), sin(angle));
    float width = 0.035;
    float d = length(s - float2(clamp(s.x, 0., 0.94), 0.)) - width;
    d = min(d, fx_branch(s, lerp(0.34, 0.44, q.x), lerp(0.2, 0.34, q.y), width * 0.8));
    d = min(d, fx_branch(s, lerp(0.58, 0.66, q.z), lerp(0.14, 0.24, q.x), width * 0.75));
    d = min(d, fx_branch(s, 0.8, 0.1, width * 0.7));
    // The plate in the middle, a hexagon ring.
    float plate = max(s.x * 0.8660254 + s.y * 0.5, s.x) - lerp(0.13, 0.22, q.w);
    return min(d, abs(plate) - width * 0.6);
}

float4 fx_snow_fragment(EffectVertex input) {
    float radius = input.a.x;
    float2 p = input.at / radius;
    float d = length(p);
    float cover;
    if (input.a.y < 0.5) {
        cover = exp(-d * d * 1.7) * saturate((1.9 - d) * 4.);
    } else if (input.a.y < 1.5) {
        float2 turned = float2(p.x * input.a.w - p.y * input.a.z, p.x * input.a.z + p.y * input.a.w);
        cover = saturate(0.5 - fx_crystal(turned, input.b) * radius) + 0.1 * exp(-d * d * 2.5);
    } else {
        cover = smoothstep(1., 0.25, d);
    }
    float alpha = saturate(cover) * input.tint.a;
    return float4(input.tint.rgb * alpha, alpha);
}

// ---------------------------------------------------------------- sky

static const float3 CURTAIN = float3(0.10, 0.62, 0.52);
static const float3 CREST = float3(0.36, 0.26, 0.86);

static const float SKY_UNIT = 800.; // logical pixels in the curtains' unit

// A curtain at `x`: how far down its foot is, how fast it fades up from there, how bright it is.
float3 fx_curtain(float x, float k) {
    float t = fx_time;
    float bend = fx_noise(float2(x * 1.5 + k * 7.3 + t * 0.018, t * 0.03 + k * 3.1));
    float fold = fx_noise(float2(x * 4.2 - t * 0.03 + k * 11., t * 0.05));
    float foot = 0.30 + 0.24 * k + 0.30 * (bend - 0.5) + 0.07 * (fold - 0.5);
    float rays = 0.55 + 0.45 * fx_noise(float2(x * 17. + fold * 4. + k * 5., t * 0.09));
    float gaps = smoothstep(0.12, 0.62, fx_noise(float2(x * 0.9 + k * 4.7 - t * 0.012, k * 9. + t * 0.02)));
    return float3(foot, lerp(5.5, 4., bend), rays * gaps * (1. - 0.35 * k));
}

// params: the page's color, the number of strips. All the noise runs along `x`, so a strip's edges carry it for every
// pixel between them.
void fx_sky_vertex(uint id, float2 unit, out Bounds box, out float2 at, out float4 a, out float4 b) {
    float left = floor(fx_bounds.size.x * float(id) / fx_params.w);
    float right = floor(fx_bounds.size.x * float(id + 1u) / fx_params.w);
    box.origin = fx_bounds.origin + float2(left, 0.);
    box.size = float2(right - left, fx_bounds.size.y);
    at = float2(left, 0.) + unit * box.size;
    float x = at.x / (fx_scale * SKY_UNIT);
    a = float4(fx_curtain(x, 0.), 0.);
    b = float4(fx_curtain(x, 1.), 0.);
}

float3 fx_glow(float3 curtain, float down) {
    float up = curtain.x - down;
    float light = smoothstep(-0.05, 0.04, up) * exp(-max(up, 0.) * curtain.y) * curtain.z;
    return lerp(CURTAIN, CREST, saturate(up * 3.2)) * light;
}

float4 fx_sky_fragment(EffectVertex input) {
    float down = input.at.y / fx_bounds.size.y;
    float3 color = fx_params.rgb * lerp(0.62, 1.12, smoothstep(0., 1., down));
    color += float3(0.010, 0.018, 0.045) * exp(-down * 3.);
    // Snowlight over the ground.
    color += float3(0.014, 0.024, 0.044) * pow(saturate(down), 3.);
    float y = input.at.y / (fx_scale * SKY_UNIT);
    color += 0.34 * (fx_glow(input.a.xyz, y) + fx_glow(input.b.xyz, y));
    // Dithered: a night this dark bands in 8 bits.
    color += (fx_cell(int2(input.position.xy)) - 0.5) / 255.;
    return float4(saturate(color), 1.);
}

// ---------------------------------------------------------------- snow lying on a box

static const float CAP_DRIP = 7.5;
static const float CAP_ROOM = 3.;
static const float CAP_CELL = 10.;

// params: the corner radius, the depth, the box's place and its turn there, which tell drifts apart
void fx_cap_vertex(float2 unit, out Bounds box, out float2 at) {
    float s = fx_scale;
    float2 origin = float2(-CAP_ROOM, -fx_params.y - CAP_ROOM) * s;
    float2 size = float2(fx_bounds.size.x + 2. * CAP_ROOM * s, (fx_params.x + fx_params.y + 2. * CAP_ROOM + CAP_DRIP) * s);
    box.origin = fx_bounds.origin + origin;
    box.size = size;
    at = origin + unit * size;
}

// How far snow hangs under the edge at `x`: a soft lip with rounded drips melted into it, an icicle now and then.
float fx_hang(float x, float seed) {
    float hang = 1.1 + 1.6 * fx_noise(float2(x / 13. + seed * 3.3, seed + 4.));
    float cell = floor(x / CAP_CELL);
    [unroll] for (int i = -1; i <= 1; i++) {
        float4 r = fx_rand4(uint(int(cell) + i + 4096) * 31u + uint(seed * 977.));
        float t = abs(x - (cell + float(i) + 0.2 + 0.6 * r.x) * CAP_CELL);
        float drip;
        if (r.w > 0.9) {
            drip = CAP_DRIP * saturate(1. - t / 2.3);
        } else {
            t /= lerp(3.6, 7., r.z);
            drip = lerp(0., CAP_DRIP - 1.5, r.y * r.y) * sqrt(saturate(1. - t * t));
        }
        float melt = saturate(0.5 + 0.5 * (drip - hang) / 2.);
        hang = lerp(hang, drip, melt) + 2. * melt * (1. - melt);
    }
    return hang;
}

// The snow's top over the box's edge at `x`, and how far it hangs under it; logical px.
float2 fx_drift(float x, float width, float depth, float seed) {
    float ends = saturate(min(x + 1., width + 1. - x) / (2. * depth));
    float rounded = sqrt(ends * (2. - ends));
    float broad = fx_noise(float2(x / (5.4 * depth) + seed * 13.7, seed));
    float fine = fx_noise(float2(x / (1.5 * depth) + seed * 5.1, seed + 9.));
    float top = depth * (0.30 + 0.62 * broad + 0.18 * fine) * rounded;
    return float2(top, fx_hang(x, seed) * saturate(ends * 1.6));
}

float4 fx_cap_fragment(EffectVertex input) {
    float s = fx_scale;
    float2 p = input.at / s;
    float width = fx_bounds.size.x / s;
    float corner = min(fx_params.x, width * 0.5);
    float depth = fx_params.y;
    float seed = fx_params.z + fx_params.w;
    // It settles as the effects start, each box at its own pace.
    float settled = smoothstep(0., 1., (fx_time - frac(seed * 0.37)) / 3.);

    float2 drift = fx_drift(p.x, width, depth, seed) * settled;
    float2 next = fx_drift(p.x + 1., width, depth, seed) * settled;
    float slope = next.x - drift.x;
    // The box's outline drops away round its corners, and the snow on it with it.
    float in_corner = max(corner - min(p.x, width - p.x), 0.);
    float drop = corner - sqrt(max(corner * corner - in_corner * in_corner, 0.));
    float up = -p.y + drop;

    float over = (up - drift.x) / sqrt(1. + slope * slope);
    float under = -drift.y - up;
    float d = max(over, under) * s;
    float outside = max(-1.5 - p.x, p.x - width - 1.5) * s;
    float cover = saturate(0.5 - max(d, outside)) * step(0.001, settled);

    float body = max(drift.x + drift.y, 1.);
    float sunk = saturate((drift.x - up) / body);
    float light = saturate(0.72 - slope * 0.75);
    float3 lit = float3(0.965, 0.98, 1.);
    float3 shade = float3(0.55, 0.67, 0.88);
    float3 color = lerp(lit, shade, smoothstep(0.28, 1.05, sunk) * 0.85);
    color *= lerp(0.86, 1.03, light);
    // The crest catches the light; grain keeps the face from looking poured.
    color += 0.10 * exp(-max(drift.x - up, 0.) * 0.9);
    color += (fx_noise(p * 1.4 + seed * 31.) - 0.5) * 0.055;
    int2 cell = int2(floor(p / 2.6)) + int(seed * 977.);
    float spark = fx_cell(cell);
    float2 in_cell = frac(p / 2.6) - 0.5;
    float glint = step(0.972, spark) * pow(saturate(0.5 + 0.5 * sin(fx_time * lerp(0.6, 1.9, frac(spark * 91.7)) + spark * 811.)), 9.);
    color += glint * exp(-dot(in_cell, in_cell) * 14.) * 0.9;

    // A soft shadow under what hangs.
    float shadow = up < 0. ? 0.34 * exp(-max(under, 0.) * 0.75) * saturate(drift.y - 0.8) * step(0., p.x) * step(p.x, width) : 0.;
    float alpha = cover + (1. - cover) * shadow;
    return float4(saturate(color) * cover, alpha);
}

// ---------------------------------------------------------------- a string of lights

static const float WIRE_REACH = 30.;

float3 fx_bulb(uint i) {
    static const float3 COLORS[5] = {
        float3(1.00, 0.74, 0.34), float3(1.00, 0.30, 0.26), float3(0.36, 0.86, 0.52),
        float3(1.00, 0.86, 0.60), float3(0.40, 0.66, 1.00)
    };
    return COLORS[i % 5u];
}

// params: the spacing of the bulbs, the sag, how many hang between two hooks
float fx_wire(float x) {
    float span = fx_params.x * fx_params.z;
    float u = frac(x / span) * 2. - 1.;
    return fx_params.y * (1. - u * u);
}

void fx_garland_vertex(uint id, float2 unit, out Bounds box, out float2 at, out float4 a, out float4 tint) {
    float s = fx_scale;
    float x = (float(id) + 0.5) * fx_params.x;
    float2 origin = float2(x - WIRE_REACH, -6.);
    float2 size = float2(2. * WIRE_REACH, fx_params.y + WIRE_REACH + 12.);
    box.origin = fx_bounds.origin + origin * s;
    box.size = size * s;
    at = (origin + unit * size) * s;
    float4 r = fx_rand4(id * 5u + 77u);
    // Each color takes its turn; a bulb now and then is a little out of step.
    float wave = 0.5 + 0.5 * sin(fx_time * 0.95 + float(id % 5u) * 1.2566 + r.x * 0.9);
    float pulse = lerp(0.32, 1., wave * wave * (3. - 2. * wave));
    a = float4(x, fx_wire(x), pulse, (r.y - 0.5) * 0.5);
    tint = float4(fx_bulb(id), 1.);
}

float4 fx_garland_fragment(EffectVertex input) {
    float s = fx_scale;
    float2 p = input.at / s;
    float2 bulb = input.a.xy;
    float pulse = input.a.z;
    float4 color = 0.;

    // The wire: each instance draws its own span of it.
    if (abs(p.x - bulb.x) <= fx_params.x * 0.5) {
        float y = fx_wire(p.x);
        float slope = fx_wire(p.x + 0.5) - fx_wire(p.x - 0.5);
        float wire = abs(p.y - y) / sqrt(1. + slope * slope);
        float cover = saturate((0.75 - wire) * s + 0.5);
        color = float4(float3(0.12, 0.20, 0.17) * cover, cover);
    }

    float2 q = p - bulb;
    float c = cos(input.a.w);
    float n = sin(input.a.w);
    q = float2(q.x * c - q.y * n, q.x * n + q.y * c);
    // The socket, then the glass under it.
    float2 box = abs(q - float2(0., 1.6)) - float2(1.25, 1.7);
    float socket = saturate(0.5 - (length(max(box, 0.)) + min(max(box.x, box.y), 0.) - 0.4) * s);
    color = lerp(color, float4(0.10, 0.16, 0.15, 1.), socket);
    float2 g = q - float2(0., 6.4);
    float taper = g.y < 0. ? 3.9 : 3.3;
    float glass = (length(g / float2(2.55, taper)) - 1.) * 2.7;
    float cover = saturate(0.5 - glass * s);
    float core = exp(-dot(g / float2(1.7, 2.5), g / float2(1.7, 2.5)));
    float3 lamp = input.tint.rgb * lerp(0.42, 1.05, pulse) + core * pulse * float3(0.75, 0.7, 0.6);
    lamp += 0.35 * exp(-dot(g - float2(-0.9, -1.4), g - float2(-0.9, -1.4)) * 2.2);
    color = lerp(color, float4(saturate(lamp), 1.), cover);

    float far = length(g);
    float halo = 0.42 * exp(-far * far / 60.) + 0.17 * exp(-far * far / 330.);
    halo *= smoothstep(WIRE_REACH, WIRE_REACH * 0.55, far) * pulse;
    // Light adds to what is there: no alpha of its own.
    color.rgb += input.tint.rgb * halo * (1. - 0.6 * cover);
    return color;
}

// ----------------------------------------------------------------

EffectVertex effect_vertex(uint vertex_id: SV_VertexID, uint instance_id: SV_InstanceID) {
    float2 unit = float2(float(vertex_id & 1u), 0.5 * float(vertex_id & 2u));
    Bounds box = fx_bounds;
    float2 at = unit * fx_bounds.size;
    float4 a = 0., b = 0., tint = 0.;
    if (fx_kind == FX_SKY) {
        fx_sky_vertex(instance_id, unit, box, at, a, b);
    } else if (fx_kind == FX_SNOW) {
        fx_snow_vertex(instance_id, unit, box, at, a, b, tint);
    } else if (fx_kind == FX_CAP) {
        fx_cap_vertex(unit, box, at);
    } else if (fx_kind == FX_GARLAND) {
        fx_garland_vertex(instance_id, unit, box, at, a, tint);
    }
    // Cut to the mask, the coordinate cut with it.
    float2 low = box.origin;
    float2 high = box.origin + box.size;
    float2 place = low + unit * box.size;
    float2 cut = clamp(place, fx_mask.origin, fx_mask.origin + fx_mask.size);
    float2 moved = cut - place;
    EffectVertex output;
    output.position = to_device_position_impl(cut);
    if (any(high <= fx_mask.origin) || any(low >= fx_mask.origin + fx_mask.size) || (fx_kind == FX_SNOW && tint.a <= 0.004)) {
        output.position = CULLED_POSITION;
    }
    output.at = at + moved;
    output.a = a;
    output.b = b;
    output.tint = tint;
    return output;
}

float4 fx_layer(EffectVertex input) {
    [branch] if (fx_kind == FX_SNOW) {
        return fx_snow_fragment(input);
    }
    [branch] if (fx_kind == FX_CAP) {
        return fx_cap_fragment(input);
    }
    [branch] if (fx_kind == FX_GARLAND) {
        return fx_garland_fragment(input);
    }
    return fx_sky_fragment(input);
}

float4 effect_fragment(EffectVertex input): SV_Target {
    return fx_layer(input) * fx_opacity;
}
