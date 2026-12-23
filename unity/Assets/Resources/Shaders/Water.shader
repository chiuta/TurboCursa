Shader "TC/Water"
{
    Properties { _Color ("Color", Color) = (0.03,0.16,0.24,1) _Scroll ("Scroll", Float) = 0 }
    SubShader
    {
        Tags { "RenderType"="Opaque" }
        CGPROGRAM
        #pragma surface surf Standard
        #pragma target 3.5
        struct Input { float3 worldPos; };
        fixed4 _Color;
        float _Scroll;
        void surf (Input IN, inout SurfaceOutputStandard o)
        {
            float2 p = float2(IN.worldPos.x, IN.worldPos.z + _Scroll);
            float t = _Time.y;
            float dx = cos(p.x * 0.55 + t * 1.3) * 0.12 + cos((p.x + p.y) * 1.7 - t * 2.1) * 0.07;
            float dz = cos(p.y * 0.45 + t * 1.1) * 0.12 + cos((p.x - p.y) * 1.3 + t * 1.7) * 0.07;
            // tangent space of a flat, upward facing quad
            o.Normal = normalize(float3(dx, dz, 1));
            o.Albedo = _Color.rgb;
            o.Smoothness = 0.93;
            o.Metallic = 0.2;
        }
        ENDCG
    }
    FallBack "Diffuse"
}
