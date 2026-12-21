#include <metal_stdlib>
using namespace metal;
typedef ulong u64;

inline u64 mulhi64(u64 a, u64 b) {
    u64 a0 = a & 0xFFFFFFFFUL, a1 = a >> 32;
    u64 b0 = b & 0xFFFFFFFFUL, b1 = b >> 32;
    u64 p00 = a0 * b0, p01 = a0 * b1, p10 = a1 * b0, p11 = a1 * b1;
    u64 mid = (p00 >> 32) + (p01 & 0xFFFFFFFFUL) + (p10 & 0xFFFFFFFFUL);
    return p11 + (p01 >> 32) + (p10 >> 32) + (mid >> 32);
}

// (lo, hi) two's complement 128-bit; dot over dim entries; returns the sign (-1, 0, 1)
kernel void dots_limbs(device const u64* rows [[buffer(0)]], device const u64* rays [[buffer(1)]],
                       device int* out [[buffer(2)]], constant uint& dim [[buffer(3)]],
                       uint t [[thread_position_in_grid]]) {
    u64 slo = 0, shi = 0;
    uint base = t * dim * 2;
    for (uint i = 0; i < dim; i++) {
        u64 alo = rows[2 * i], ahi = rows[2 * i + 1];
        u64 rlo = rays[base + 2 * i], rhi = rays[base + 2 * i + 1];
        u64 plo = alo * rlo;
        u64 phi = mulhi64(alo, rlo) + alo * rhi + ahi * rlo;
        u64 nlo = slo + plo;
        shi += phi + (nlo < slo ? 1UL : 0UL);
        slo = nlo;
    }
    long sh = (long)shi;
    int sign = (sh < 0 || (sh == 0 && slo != 0)) ? (sh < 0 ? -1 : 1) : 0;
    out[t] = sign;
}

constant uint P1 = 2147483647u;
constant uint P2 = 2147483629u;
constant uint P3 = 2147483587u;
constant uint P4 = 2147483579u;

inline uint reduce128(u64 lo, u64 hi, uint p, u64 two64, u64 two128) {
    u64 hiMod = hi % p;
    u64 lo1 = (lo >> 32) % p;
    u64 lo0 = lo & 0xFFFFFFFFUL;
    u64 two32 = (1UL << 32) % p;
    u64 loMod = (lo1 * two32 + lo0) % p;
    u64 v = (hiMod * two64 + loMod) % p;
    // two's complement: a negative value is v - 2^128 mod p
    if (hi >> 63) v = (v + p - two128) % p;
    return (uint)v;
}

kernel void dots_mod(device const u64* rows [[buffer(0)]], device const u64* rays [[buffer(1)]],
                     device uint* out [[buffer(2)]], constant uint& dim [[buffer(3)]],
                     uint t [[thread_position_in_grid]]) {
    uint ps[4] = {P1, P2, P3, P4};
    u64 t64[4];
    u64 t128[4];
    for (uint k = 0; k < 4; k++) {
        u64 p = ps[k];
        t64[k] = ((1UL << 32) % p) * ((1UL << 32) % p) % p;
        t128[k] = t64[k] * t64[k] % p;
    }
    uint acc[4] = {0u, 0u, 0u, 0u};
    uint base = t * dim * 2;
    for (uint i = 0; i < dim; i++) {
        u64 alo = rows[2 * i], ahi = rows[2 * i + 1];
        u64 rlo = rays[base + 2 * i], rhi = rays[base + 2 * i + 1];
        for (uint k = 0; k < 4; k++) {
            uint p = ps[k];
            uint av = reduce128(alo, ahi, p, t64[k], t128[k]);
            uint rv = reduce128(rlo, rhi, p, t64[k], t128[k]);
            acc[k] = (uint)((acc[k] + (u64)av * rv) % p);
        }
    }
    for (uint k = 0; k < 4; k++) out[t * 4 + k] = acc[k];
}
