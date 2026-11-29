using System;

namespace EchoGit2
{
    internal static class AppInfo
    {
        public const string Name = "EchoGit2";
        public const string Version = "1.0.0";
        public const string Tagline = "A fast, friendly Git client \u2014 no installs, no fuss.";

        public static string Title
        {
            get { return Name + " " + Version; }
        }
    }
}
