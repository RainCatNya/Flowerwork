/* main.ts */
import { createApp } from "vue";
import App from "./app/App.vue";

/* 实例化 */
const app = createApp(App)

/* 错误处理 */
const errors: string[] = [];
// app.provide("appError", errorMessage);
// 此处的错误处理是简化后的，详情见todo.md
app.config.errorHandler = (err, _instance, err_stage): void => {
  // 提交本地日志
  errors.push(`${err_stage}: ${err instanceof Error ? err.message : String(err)}`);
}

/* 挂载页面 */
app.mount("#app");