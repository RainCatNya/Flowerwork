/* 设置管理 */
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";

/* 设置项, 与 flowerwork-core 的 Settings 对应 */
export interface Settings {}

export function useSettings() {
    /* 状态 */
    const config = ref<Settings>({}); /* 默认配置文件 */

    /* 更改 */
    const get = async () => {
        config.value = await invoke<Settings>('get_settings')
    };
    const set = async () => {
        await invoke('set_settings', { settings: config.value });
    };
    // 值得注意的是, 设置项采用了v-modal来更改config.value的值

    return { config, get, set }
}