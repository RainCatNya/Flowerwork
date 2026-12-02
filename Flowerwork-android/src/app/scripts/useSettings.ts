/* 设置管理 */
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";

/* 设置项, 与 flowerwork-core 的 Settings 对应 */
export interface Settings {}

export function useSettings() {
    /* 状态 */
    const config = ref<Settings>({});

    /* 更改 */
    const get = async () => {
        config.value = await invoke<Settings>('get_settings');
    };
    const set = async () => {
        await invoke('set_settings', { settings: config.value });
    };

    return { config, get, set }
}
