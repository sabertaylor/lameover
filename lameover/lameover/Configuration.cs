using System;
using System.IO;
using System.Xml.Serialization;

namespace lameover
{
    public static class Configuration
    {
        private const string FileName = "configuration.xml";

        // %APPDATA%\lameover on Windows, ~/.config/lameover on Linux.
        private static readonly string ConfigurationDirectory =
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "lameover");

        private static string ConfigurationFile => Path.Combine(ConfigurationDirectory, FileName);

        // Shipped next to the executable; read until the user's own file has been saved.
        private static string DefaultConfigurationFile => Path.Combine(AppContext.BaseDirectory, FileName);

        public static void Save(Diversions diversions)
        {
            Directory.CreateDirectory(ConfigurationDirectory);

            XmlSerializer serializer = new XmlSerializer(typeof(Diversions));
            using (TextWriter writer = new StreamWriter(ConfigurationFile))
            {
                serializer.Serialize(writer, diversions);
            }
        }

        public static Diversions Load()
        {
            string path = File.Exists(ConfigurationFile) ? ConfigurationFile : DefaultConfigurationFile;

            if (!File.Exists(path))
            {
                var fresh = new Diversions();
                fresh.AddDiversion("Total", 0);
                return fresh;
            }

            XmlSerializer serializer = new XmlSerializer(typeof(Diversions));

            Diversions diversions;
            using (TextReader reader = new StreamReader(path))
            {
                diversions = (Diversions)serializer.Deserialize(reader);
            }

            // Fix up the deserialization.
            foreach (var process in diversions.Processes)
            {
                process.Parent = diversions;
            }

            return diversions;
        }
    }
}
