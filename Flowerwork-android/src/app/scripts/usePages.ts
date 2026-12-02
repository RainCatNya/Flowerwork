/* usePages.ts 页面管理 */
import { ref } from "vue";

/* 单例 */
export const current = ref('diary') /* 当前页 */
export const direction = ref<'forward' | 'back'>('forward') /* 切换方向 */

const stack: string[] = []; /* 页面栈 */

export function usePages() {
    /* 前进 */
    const go = (target: string) => {
        if (target === current.value) return;
        stack.push(current.value);
        direction.value = 'forward';
        current.value = target;
    };

    /* 返回 */
    const back = () => {
        const prev = stack.pop();
        if (prev === undefined) return;
        direction.value = 'back';
        current.value = prev;
    };

    return { current, direction, go, back }
}
