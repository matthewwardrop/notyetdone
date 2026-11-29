import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App.jsx';

ReactDOM.createRoot(document.getElementById('root')).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
);

// Enable VirtualKeyboard overlaysContent if supported so CSS env(keyboard-inset-*) works
if (typeof navigator !== 'undefined' && 'virtualKeyboard' in navigator) {
  try {
    navigator.virtualKeyboard.overlaysContent = true;
  } catch {
    // Ignore if not permitted
  }
}

// Register Progressive Web App Service Worker
if ('serviceWorker' in navigator) {
  const registerServiceWorker = () => {
    navigator.serviceWorker
      .register('/sw.js', { scope: '/' })
      .then((reg) => {
        reg.onupdatefound = () => {
          const installingWorker = reg.installing;
          if (installingWorker) {
            installingWorker.onstatechange = () => {
              if (
                installingWorker.state === 'installed' &&
                navigator.serviceWorker.controller
              ) {
                console.log('NotYetDone update available.');
              }
            };
          }
        };
      })
      .catch((err) => {
        console.warn('NotYetDone Service Worker registration failed:', err);
      });
  };

  if (document.readyState === 'complete') {
    registerServiceWorker();
  } else {
    window.addEventListener('load', registerServiceWorker);
  }
}
