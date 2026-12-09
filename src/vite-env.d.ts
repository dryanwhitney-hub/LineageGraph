/// <reference types="vite/client" />

declare module "*.vue" {
  import type { DefineComponent } from "vue";
  const component: DefineComponent<{}, {}, any>;
  export default component;
}

declare module "virtual:user-guide" {
  export interface UserGuideTocItem {
    id: string;
    text: string;
    level: number;
  }
  export const userGuideHtml: string;
  export const userGuideToc: UserGuideTocItem[];
  const guide: {
    html: string;
    toc: UserGuideTocItem[];
  };
  export default guide;
}
