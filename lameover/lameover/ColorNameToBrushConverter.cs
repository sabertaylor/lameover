using System;
using System.Globalization;
using Avalonia;
using Avalonia.Data.Converters;
using Avalonia.Media;

namespace lameover
{
    /// <summary>
    /// Turns a color name such as "Green" (see <see cref="Diversion.WarningLevelColor"/>) into a brush.
    /// </summary>
    public sealed class ColorNameToBrushConverter : IValueConverter
    {
        public object Convert(object value, Type targetType, object parameter, CultureInfo culture)
        {
            if (value is string name && Color.TryParse(name, out Color color))
            {
                return new SolidColorBrush(color);
            }

            return AvaloniaProperty.UnsetValue;
        }

        public object ConvertBack(object value, Type targetType, object parameter, CultureInfo culture)
        {
            throw new NotSupportedException();
        }
    }
}
