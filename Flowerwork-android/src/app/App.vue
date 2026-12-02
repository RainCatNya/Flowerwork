<!-- App.vue 根组件 -->
<template>
<div class="app-layout">
  <!-- 页面 -->
  <main class="page">
    <Transition :name="`slide-${direction}`">
        <component :is="PAGE_TABLE[current as keyof typeof PAGE_TABLE]" :key="current" />
    </Transition>
  </main>
  <!-- 星愿 -->
  <UnivButton @hold="show()" @release="hide()" :hide="univHide">
    <img :src="ASSETS.i_flowerwork" />
  </UnivButton>
  <Mask />
</div>
</template>
<style src="./App.css"></style>
<script setup lang="ts">
/* 资源 */
import { ASSETS } from "./scripts/assets.ts";
/* 脚本 */
import { computed } from "vue";
import { usePages } from "./scripts/usePages.ts"
import { useMask } from "./components/Mask.vue";

/* 页面 */
import Page_Diary from "./pages/Diary.vue";
import Page_Settings from "./pages/Settings.vue";
import Page_Editing from "./pages/Diary-editing.vue"

/* 组件 */
import UnivButton from "./components/UnivButton.vue";
import Mask from "./components/Mask.vue"

// 页面
const PAGE_TABLE = { /* 由App.vue维护的页表 */
    diary:    Page_Diary,
    settings: Page_Settings,
    editing:  Page_Editing,
};
const { current, direction } = usePages();

// 遮罩与星愿
const { show, hide } = useMask()
const univHide = computed(() => /* 收起星愿の条件 */
  (current.value === 'editing') // 隐藏的页面
)
</script>