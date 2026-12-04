using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;

namespace lameover
{
    public class ProcessTimer
    {
        public const uint IntervalSeconds = 5;

        // On Linux, ProcessName comes from /proc/<pid>/comm, which the kernel cuts to 15 characters.
        private const int LinuxProcessNameLimit = 15;

        private MainWindow mainWindow;

        public ProcessTimer(MainWindow mainWindow)
        {
            this.mainWindow = mainWindow;
        }

        /// <summary>
        /// Call on the UI thread: the diversions are updated there, while the process scan runs in the background.
        /// </summary>
        public async Task RunAsync(CancellationToken cancellationToken)
        {
            using var timer = new PeriodicTimer(TimeSpan.FromSeconds(IntervalSeconds));

            try
            {
                while (await timer.WaitForNextTickAsync(cancellationToken))
                {
                    List<string> watchedProcesses = mainWindow.BlockedDiversions.GetDiversionsLowerCase();
                    List<string> runningProcesses = await Task.Run(GetRunningProcessNames, cancellationToken);

                    List<string> activeProcesses = watchedProcesses
                        .Where(watched => runningProcesses.Any(running => IsMatch(watched, running)))
                        .Distinct()
                        .ToList();

                    mainWindow.BlockedDiversions.AddTime(activeProcesses, IntervalSeconds);
                }
            }
            catch (OperationCanceledException)
            {
                // The window closed.
            }
        }

        private static List<string> GetRunningProcessNames()
        {
            var names = new List<string>();

            foreach (Process process in Process.GetProcesses())
            {
                using (process)
                {
                    try
                    {
                        names.Add(process.ProcessName.ToLowerInvariant());
                    }
                    catch (InvalidOperationException)
                    {
                        // The process exited while we were looking.
                    }
                }
            }

            return names;
        }

        private static bool IsMatch(string watched, string running)
        {
            if (watched == running)
            {
                return true;
            }

            // A truncated Linux name matches a longer watched name that starts with it.
            return OperatingSystem.IsLinux()
                && running.Length == LinuxProcessNameLimit
                && watched.StartsWith(running, StringComparison.Ordinal);
        }
    }
}
