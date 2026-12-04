using System;
using System.IO;
using System.Threading;
using Avalonia;
using Avalonia.Controls;
using Avalonia.Interactivity;
using Avalonia.Media;

namespace lameover
{
    public partial class MainWindow : Window
    {
        public Diversions BlockedDiversions;

        private readonly CancellationTokenSource monitorCancellation = new CancellationTokenSource();

        public MainWindow()
        {
            BlockedDiversions = Configuration.Load();

            InitializeComponent();

            blockList.ItemsSource = BlockedDiversions.Processes;
            MaxTimeTextBox.Text = BlockedDiversions.NagIntervalInMinutes.ToString();

            BlockedDiversions.ResetIfNewDay();

            StartProcessMonitor();
        }

        public void StartProcessMonitor()
        {
            ProcessTimer timer = new ProcessTimer(this);

            // Started on the UI thread, so the loop updates the diversions on the UI thread too;
            // only the process scan itself runs in the background.
            _ = timer.RunAsync(monitorCancellation.Token);
        }

        private void addButton_Click(object sender, RoutedEventArgs e)
        {
            BlockedDiversions.AddDiversion(processTextBox.Text, 0);
        }

        private void removeButton_Click(object sender, RoutedEventArgs e)
        {
            if (blockList.SelectedIndex == -1)
            {
                return;
            }
            BlockedDiversions.RemoveDiversion(blockList.SelectedIndex);
        }

        private void Window_Closed(object sender, EventArgs e)
        {
            monitorCancellation.Cancel();
            Configuration.Save(BlockedDiversions);
        }

        private void MaxTimeTextButtonClick(object sender, RoutedEventArgs e)
        {
            uint maxMinutes;

            // Input validation.
            if (!uint.TryParse(MaxTimeTextBox.Text, out maxMinutes) || maxMinutes == 0)
            {
                MaxTimeTextBox.Text = "NaN";

                return;
            }

            BlockedDiversions.SetMaxTime(maxMinutes);
        }

        private async void HelpButton_Click(object sender, RoutedEventArgs e)
        {
            string helpFile = Path.Combine(AppContext.BaseDirectory, "help.txt");
            string helpText = File.Exists(helpFile) ? File.ReadAllText(helpFile) : "help.txt was not found.";

            var helpWindow = new Window
            {
                Title = "Lame Over Help",
                Width = 520,
                Height = 480,
                WindowStartupLocation = WindowStartupLocation.CenterOwner,
                Content = new ScrollViewer
                {
                    Content = new SelectableTextBlock
                    {
                        Text = helpText,
                        Margin = new Thickness(12),
                        TextWrapping = TextWrapping.Wrap
                    }
                }
            };

            await helpWindow.ShowDialog(this);
        }
    }
}
