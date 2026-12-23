using UnityEditor;
using UnityEditor.SceneManagement;
using UnityEngine;

public static class BuildMenu
{
    const string Scene = "Assets/Main.unity";

    [InitializeOnLoadMethod]
    static void Settings()
    {
        PlayerSettings.colorSpace = ColorSpace.Linear;
        PlayerSettings.productName = "TurboCursa 3D";
    }

    static void EnsureScene()
    {
        if (!System.IO.File.Exists(Scene))
        {
            var s = EditorSceneManager.NewScene(NewSceneSetup.EmptyScene, NewSceneMode.Single);
            EditorSceneManager.SaveScene(s, Scene);
        }
        EditorBuildSettings.scenes = new[] { new EditorBuildSettingsScene(Scene, true) };
    }

    static void Build(BuildTarget target, string path)
    {
        EnsureScene();
        var report = BuildPipeline.BuildPlayer(new[] { Scene }, path, target, BuildOptions.None);
        Debug.Log("Build: " + report.summary.result + " -> " + path);
    }

    [MenuItem("TurboCursa/Build Linux")] static void Linux() => Build(BuildTarget.StandaloneLinux64, "Builds/Linux/TurboCursa3D");
    [MenuItem("TurboCursa/Build Windows")] static void Windows() => Build(BuildTarget.StandaloneWindows64, "Builds/Windows/TurboCursa3D.exe");
    [MenuItem("TurboCursa/Build WebGL")] static void Web() => Build(BuildTarget.WebGL, "Builds/WebGL");
    [MenuItem("TurboCursa/Build Android")] static void Android() => Build(BuildTarget.Android, "Builds/Android/TurboCursa3D.apk");
}
