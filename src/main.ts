import { createApp, defineAsyncComponent } from 'vue';
import i18n from './i18n';

const isUserGuide =
  new URLSearchParams(window.location.search).get('view') === 'user-guide';

const RootComponent = isUserGuide
  ? defineAsyncComponent(() => import('./components/UserGuideWindow.vue'))
  : defineAsyncComponent(() => import('./App.vue'));

const app = createApp(RootComponent);
app.use(i18n);
app.mount('#app');