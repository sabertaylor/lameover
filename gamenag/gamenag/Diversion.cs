using System;
using System.ComponentModel;
using System.Xml.Serialization;

namespace gamenag
{
    public class Diversion : INotifyPropertyChanged
    {
        public event PropertyChangedEventHandler PropertyChanged;

        [XmlIgnore]
        public Diversions Parent;

        [XmlElement]
        public string Process { get; set; }

        private string minutes = "0m";
        
        [XmlIgnore]
        public string MinutesUsed
        {
            get
            {
                return minutes;
            }
            set
            {
                if (value != minutes)
                {
                    minutes = value;
                    OnPropertyChanged(new PropertyChangedEventArgs("MinutesUsed"));
                }
            }
        }

        private uint completion;
        [XmlIgnore]
        public uint Completion
        {
            get
            {
                return completion;
            }
            set
            {
                if (value != completion)
                {
                    completion = value;
                    OnPropertyChanged(new PropertyChangedEventArgs("Completion"));
                }
            }
        }

        [XmlIgnore]
        private uint completedIntervals
        {
            get
            {
                return (uint)(ElapsedSeconds / 60 / Parent.NagIntervalInMinutes);
            }
            set
            {
            }
        }

        [XmlIgnore]
        private string warningLevelColor;
        public string WarningLevelColor
        {
            get
            {
                return GetWarningColor();
            }
            set
            {
            }
        }

        private uint elapsedSeconds;
        [XmlElement]
        public uint ElapsedSeconds
        {
            get
            {
                return elapsedSeconds;
            }
            set
            {
                elapsedSeconds = value;
                MinutesUsed = string.Format("{0}m", (elapsedSeconds / 60));

                // Parent is null while the XML is deserialized; Configuration.Load calls UpdateProgress afterwards.
                if (Parent != null)
                {
                    UpdateProgress();
                }
            }
        }

        public void AddSeconds(uint seconds)
        {
            uint oldCompletedIntervals = completedIntervals;
            ElapsedSeconds += seconds;

            if (Process != "Total")
            {
                // Add to "Total"
                Parent.Processes[Parent.Processes.Count - 1].AddSeconds(seconds);
            }

            if (Process == "Total")
            {
                if (completedIntervals != oldCompletedIntervals)
                {
                    NagTheUser();
                }
            }
        }

        /// <summary>
        /// Recalculates the progress bar (percent through the current interval) and its color
        /// from the elapsed time and the nag interval.
        /// </summary>
        public void UpdateProgress()
        {
            Completion = (uint)(100.0 * ElapsedSeconds / 60 / Parent.NagIntervalInMinutes) % 100;
            OnPropertyChanged(new PropertyChangedEventArgs("WarningLevelColor"));
        }

        public void NagTheUser()
        {
            UserAlert.Current.Beep();
            UserAlert.Current.Speak(string.Format("You have been using all watched processes for {0} minutes.", (int)(ElapsedSeconds / 60)));
        }

        public void OnPropertyChanged(PropertyChangedEventArgs e)
        {
            if (PropertyChanged != null)
            {
                PropertyChanged(this, e);
            }
        }

        private string GetWarningColor()
        {
            switch (completedIntervals)
            {
                case 0 : return "Green";
                case 1 : return "Yellow";
                case 2 : return "Red";
                default : return "Black";
            };
        }
    }
}
