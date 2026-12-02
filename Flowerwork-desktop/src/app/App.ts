/* 脚本 */
import { defineComponent, reactive } from "vue";
import { useWindow } from "./scripts/useWindow"
import { usePages } from "./scripts/usePages";

/* 页面 */
import Homepage from "./pages/Homepage.vue"
import Diary from "./pages/Diary.vue"
import Settings from "./pages/Settings.vue";

export default defineComponent({
  setup() {
    /* 解包 */
    const windowControl = reactive(useWindow())
    const pageControl = reactive(usePages(
      { 'homepage': Homepage,
        'diary': Diary,
        'settings': Settings,
      }, 'homepage'
    ))

    /* 包装并传递 */
    return {
      Win: windowControl,    /* 窗口控制 */
      Page: pageControl,     /* 页面控制 */
    };
  },
});
