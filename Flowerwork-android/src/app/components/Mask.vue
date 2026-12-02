<!-- Mask.vue -->
<template>
  <Teleport to="body">
    <Transition name="fade">
      <div v-if="visible" class="overlay" @click="hide" @touchmove.prevent></div>
    </Transition>
  </Teleport>
</template>

<script lang="ts">
import { ref } from "vue";
const visible = ref(false); /* 显示 */

export function useMask() {
    return {
        visible,
        show: () => { visible.value = true; },
        hide: () => { visible.value = false; },
        toggle: () => { visible.value = !visible.value; },
    };
}
</script>

<script setup lang="ts">
const { hide } = useMask();
</script>

<style scoped>
.overlay {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.5);
  z-index: var(--layer-mask);
  touch-action: none;
} 

/* 淡入淡出 */
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.18s ease;
}
.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>