import { createApp } from "vue";
import App from "./App.vue";
import { naive } from "./plugins/naive";

// 抑制 ResizeObserver 的警告消息
// 这是一个已知的浏览器问题，通常不会影响应用功能
const resizeObserverErrorHandler = (e: ErrorEvent) => {
  if (e.message?.includes('ResizeObserver loop completed with undelivered notifications')) {
    e.stopImmediatePropagation();
    return false;
  }
  return true;
};

// 添加错误监听器
window.addEventListener('error', resizeObserverErrorHandler);

// 也处理未捕获的 promise 拒绝
window.addEventListener('unhandledrejection', (e) => {
  if (e.reason?.message?.includes('ResizeObserver loop completed with undelivered notifications')) {
    e.preventDefault();
  }
});

createApp(App).use(naive).mount("#app");
