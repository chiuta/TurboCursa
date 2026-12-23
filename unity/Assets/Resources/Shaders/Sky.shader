Shader "TC/Sky"
{
    Properties { _Night ("Night", Range(0,1)) = 0 _SunDir ("Sun", Vector) = (0,0.15,1,0) }
    SubShader
    {
        Tags { "Queue"="Background" "RenderType"="Background" "PreviewType"="Skybox" }
        Cull Off ZWrite Off
        Pass
        {
            CGPROGRAM
            #pragma vertex vert
            #pragma fragment frag
            #include "UnityCG.cginc"
            float _Night;
            float4 _SunDir;
            struct v2f { float4 pos : SV_POSITION; float3 dir : TEXCOORD0; };
            v2f vert (appdata_base v) { v2f o; o.pos = UnityObjectToClipPos(v.vertex); o.dir = v.vertex.xyz; return o; }
            float hash (float3 p) { return frac(sin(dot(p, float3(12.9898, 78.233, 37.719))) * 43758.5453); }
            float noise (float2 p)
            {
                float2 i = floor(p), f = frac(p); f = f * f * (3 - 2 * f);
                float a = hash(float3(i, 0)), b = hash(float3(i + float2(1,0), 0));
                float c = hash(float3(i + float2(0,1), 0)), d = hash(float3(i + float2(1,1), 0));
                return lerp(lerp(a, b, f.x), lerp(c, d, f.x), f.y);
            }
            half4 frag (v2f i) : SV_Target
            {
                float3 d = normalize(i.dir);
                float h = saturate(d.y);
                float3 dusk = lerp(float3(1.0, 0.42, 0.18), float3(0.16, 0.20, 0.52), pow(h, 0.45));
                float3 night = lerp(float3(0.05, 0.08, 0.18), float3(0.005, 0.008, 0.03), pow(h, 0.5));
                float3 col = lerp(dusk, night, _Night);
                float s = max(0, dot(d, normalize(_SunDir.xyz)));
                col += (pow(s, 900) * 5 + pow(s, 20) * 0.22) * lerp(float3(1, 0.6, 0.3), float3(0.35, 0.4, 0.55), _Night);
                float2 uv = d.xz / (d.y + 0.12);
                float c = noise(uv * 1.6 + _Time.y * 0.01) * 0.6 + noise(uv * 4.3) * 0.3 + noise(uv * 11) * 0.1;
                c = smoothstep(0.55, 0.85, c) * saturate(d.y * 8);
                col = lerp(col, lerp(float3(1.0, 0.55, 0.45), float3(0.07, 0.09, 0.16), _Night), c * 0.7);
                float star = step(0.9975, hash(floor(d * 260))) * h * _Night * (1 - c);
                col += star * 3;
                return half4(col, 1);
            }
            ENDCG
        }
    }
}
