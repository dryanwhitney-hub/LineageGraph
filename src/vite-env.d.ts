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
  export interface CompiledUserGuide {
    locale: string;
    html: string;
    toc: UserGuideTocItem[];
  }
  export const availableGuideLocales: readonly string[];
  export function loadUserGuide(locale: string): Promise<CompiledUserGuide>;
  const guide: {
    availableGuideLocales: readonly string[];
    loadUserGuide: (locale: string) => Promise<CompiledUserGuide>;
  };
  export default guide;
}
