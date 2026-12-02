<!-- Diary-editing.vue -->
<template>
<div class="page-root"> <!-- 滚动容器 -->
  <!-- 标题栏 -->
  <div class="act-bar">
    <button @click="back()">返回</button>
    <p>编辑</p>
  </div>

  <div id="page">
    <textarea/>
  </div>
</div>
</template>
<script setup lang="ts">
import { usePages } from "../scripts/usePages"

const { back } = usePages();
</script>
<style scoped>
.page-root {
  display: flex;
  flex-direction: column;
}

.act-bar > button {
  margin-left: 15px 
}

#page {
  flex: 1;
  min-height: 0;
  display: flex;
}

#page > textarea {
  flex: 1;
  width: 100%;
  resize: none;
  padding-top: 10px;
  padding-left: 22px;
  padding-right: 22px;
  font-size: 20px;
  line-height: 30px;
}
</style>