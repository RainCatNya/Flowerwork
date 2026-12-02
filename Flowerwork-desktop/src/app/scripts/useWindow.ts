/* 窗口属性管理 */
import { onMounted, onUnmounted, ref } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";

export function useWindow() {
	/* 窗口状态 */
	const win = getCurrentWindow(); /* 句柄 */
  	const focused = ref(true);      /* 是否获得焦点 */
  	const maximized = ref(false);   /* 是否处于最大化 */

	/* 窗口操作 */
	const control = async (action: "minimize" | "toggleMaximize" | "close"): Promise<void> => {
		switch (action) {
			case "minimize": { return win.minimize() }
		 	case "toggleMaximize": { return win.toggleMaximize() }
			case "close": { return win.close() }
		default: return;
		}
	}

	/* 声明回调 */
	let unsub_onFocus: (() => void) | null;
	let unsub_onResized: (() => void) | null;

	onMounted( async() => {
		/* 获取初始状态 */
		focused.value = await win.isFocused();
		maximized.value = await win.isMaximized();

		/* 接受Tauri信号并变更属性 */
		unsub_onFocus = await win.onFocusChanged( async ({payload}) => { focused.value = payload })
		unsub_onResized = await win.onResized( async () => { maximized.value = await win.isMaximized() })
	});
	onUnmounted( async() => {
		unsub_onFocus?.();
		unsub_onResized?.();
	})
	
	return { focused, maximized, control }
}