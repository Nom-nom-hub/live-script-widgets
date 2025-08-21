// Weather Widget Script
// Package: Weather Widget v1.0.0
// Author: Widget Community

widget.setText("Loading weather...");

async function updateWeather() {
  try {
    // Note: In a real implementation, you'd use a proper weather API
    // For demo purposes, we'll simulate weather data
    const mockWeatherData = {
      temperature: Math.floor(Math.random() * 30) + 60,
      condition: ["Sunny", "Cloudy", "Partly Cloudy", "Rainy"][Math.floor(Math.random() * 4)],
      humidity: Math.floor(Math.random() * 50) + 30,
      location: "Your City"
    };

    const weatherText = `${mockWeatherData.location}
${mockWeatherData.temperature}°F - ${mockWeatherData.condition}
Humidity: ${mockWeatherData.humidity}%`;

    widget.setText(weatherText);
  } catch (error) {
    widget.setText("Weather unavailable");
  }
}

// Update weather immediately and then every 5 minutes
updateWeather();
widget.on("timer", 300000, updateWeather);