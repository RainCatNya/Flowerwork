<!-- UnivButton.vue 星愿 -->
<template>
  <button class="univ-btn" :class="{ holding, hide }"
    @pointerdown="startHold" @pointerup="endHold" @pointercancel="endHold" @contextmenu.prevent>
    <slot/>
  </button>
</template>
<script setup lang="ts">
import { onBeforeUnmount, ref } from "vue";

const props = withDefaults(defineProps<{ duration?: number; hide?: boolean }>(), {
  duration: 80,
  hide: false,
});
const emit = defineEmits<{ hold: []; release: [] }>(); /* 回调 */

const holding = ref(false);
let holdTimer: number | undefined;

function startHold(e: PointerEvent) {
  (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  holdTimer = window.setTimeout(() => {
    holding.value = true;
    emit("hold");
  }, props.duration);
}
function endHold() {
  clearTimeout(holdTimer);
  holdTimer = undefined;
  if (!holding.value) return;
  holding.value = false;
  emit("release");
}

onBeforeUnmount(() => clearTimeout(holdTimer));
</script>
<style scoped>
button.univ-btn {
  display: flex;
  position: fixed;
  background-color: #fff;
  bottom: 3%;
  right: 5%;
  height: var(--c-btn-size);
  width: var(--c-btn-size);
  border-radius: var(--c-btn-size);
  color: var(--theme);
  justify-content: center;
  align-items: center;
  box-shadow: 10px 10px 20px rgba(0, 0, 0, 0.15);
  border: 1px solid #ccc;
  z-index: calc(var(--layer-mask) + 1); /* 浮在遮罩之上 */
  touch-action: none;                   /* 按住时不触发滚动 */
  transition: background-color 0.2s ease,  transform 0.6s cubic-bezier(0.14, 1.18, 0.78, 0.96);
} @media (hover: hover) and (pointer: fine) { /* 按压状态 */
  button:hover {
    background-color: #444444;
  }
} button.holding {
  background-color: #444444;
  transition:  transform .3s cubic-bezier(.68, -.55, .27, 1.55);
  transform: scale(1.2);
} button * {
  width: 60px;
  height: 60px;
} button.hide {
  transition: transform .45s cubic-bezier(0.53, -0.32, 0.81, 0.17);
  pointer-events: none;
  transform: scale(0);
}
</style>