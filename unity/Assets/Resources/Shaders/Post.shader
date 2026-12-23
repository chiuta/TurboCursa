Shader "Hidden/TC/Post"
{
    Properties { _MainTex ("", 2D) = "black" {} }
    CGINCLUDE
    #include "UnityCG.cginc"
    sampler2D _MainTex, _Bloom;
    float4 _MainTex_TexelSize;
    float _Blur;
    half3 box (float2 uv, float o)
    {
        float2 t = _MainTex_TexelSize.xy * o;
        return (tex2D(_MainTex, uv + float2(-t.x, -t.y)).rgb + tex2D(_MainTex, uv + float2(t.x, -t.y)).rgb
              + tex2D(_MainTex, uv + float2(-t.x, t.y)).rgb + tex2D(_MainTex, uv + t).rgb) * 0.25;
    }
    half4 bright (v2f_img i) : SV_Target
    {
        half3 c = box(i.uv, 1);
        half l = max(c.r, max(c.g, c.b));
        return half4(c * max(0, l - 0.9) / max(l, 0.001), 1);
    }
    half4 down (v2f_img i) : SV_Target { return half4(box(i.uv, 1), 1); }
    half4 up (v2f_img i) : SV_Target { return half4(box(i.uv, 0.5), 1); }
    half4 combine (v2f_img i) : SV_Target
    {
        float2 q = i.uv - 0.5;
        // speed blur towards the edges
        half3 c = 0;
        for (int k = 0; k < 8; k++) c += tex2D(_MainTex, i.uv - q * dot(q, q) * _Blur * k / 8.0).rgb;
        c /= 8;
        c += tex2D(_Bloom, i.uv).rgb * 0.7;
        c *= 1.05;
        c = saturate((c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14)); // ACES fit
        c *= 1 - dot(q, q) * 0.55;
        #ifdef UNITY_COLORSPACE_GAMMA
        c = pow(c, 1 / 1.1);
        #endif
        return half4(c, 1);
    }
    ENDCG
    SubShader
    {
        Cull Off ZWrite Off ZTest Always
        Pass { CGPROGRAM
            #pragma vertex vert_img
            #pragma fragment bright
            ENDCG }
        Pass { CGPROGRAM
            #pragma vertex vert_img
            #pragma fragment down
            ENDCG }
        Pass { Blend One One
            CGPROGRAM
            #pragma vertex vert_img
            #pragma fragment up
            ENDCG }
        Pass { CGPROGRAM
            #pragma vertex vert_img
            #pragma fragment combine
            ENDCG }
    }
}
