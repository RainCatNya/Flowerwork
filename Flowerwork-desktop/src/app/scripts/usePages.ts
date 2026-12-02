/* 页面管理 */
import { ref, markRaw, Component } from "vue";

export function usePages( pageTable:Record<string, Component>, initial:string) {
    /* 页面状态 */
    const current = ref(initial);        /* 当前 */
    const table = markRaw(pageTable);    /* 页表, 组件不参与响应式 */

    /* 更改页面 */
    const go = (target: string) => {
        if (target in table) { current.value = target;}
    }
    const btnTo = (key: string) => ({ /* 按钮跳转 */
        onClick: () => go(key),
        class: { active: current.value === key },
    });

    return { current, table, go, btnTo }
}