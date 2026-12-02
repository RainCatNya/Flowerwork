/* 日记, 数据由 Rust 读取并按时间倒序 */
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";

/* 日记条目, 与 flowerwork-core 的 DiaryEntry 对应 */
export interface DiaryEntry {
  timestamp: number;
  info: string;
  text: string;
}

export function useDiary() {
    const entries = ref<DiaryEntry[]>([]);

    /* 读取: 开发环境走 Vite 的静态数据, 发布环境问 Rust */
    const load = async () => {
        if (import.meta.env.DEV) {
            const res = await fetch("/dev/diary-data.json");
            entries.value = await res.json();
            return;
        }
        entries.value = await invoke<DiaryEntry[]>("get_diary");
    };

    return { entries, load }
}
