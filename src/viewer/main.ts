import { createApp } from 'vue';
import ViewerApp from './ViewerApp.vue';

if ('serviceWorker' in navigator && window.location.protocol.startsWith('http')) {
  window.addEventListener('load', () => {
    const hadController = Boolean(navigator.serviceWorker.controller);
    let refreshing = false;
    navigator.serviceWorker.addEventListener('controllerchange', () => {
      if (!hadController || refreshing) return;
      refreshing = true;
      window.location.reload();
    });
    navigator.serviceWorker.register('./sw.js').catch(() => {
      // ignore SW registration failure in dev/preview contexts
    });
  });
}

createApp(ViewerApp).mount('#viewer-app');
