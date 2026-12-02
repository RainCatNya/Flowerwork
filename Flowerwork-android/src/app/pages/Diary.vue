<!-- Diary.vue -->
<template>
<div class="page-root"> <!-- 滚动容器 -->
  <!-- 标题栏 -->
  <div class="act-bar">
    <button><img :src="ASSETS.i_flowerwork"></button>
    <p>日记</p>
  </div>
  
  <div id="page">    
    <div class="line"/>
      <div class="diary" v-for="e in entries" :key="e.timestamp">
        <div class="line"/>
        <div id="Time-indecator">
          <div class="timeball"/>
          <!-- TODO | 移动时间位置 -->
        </div>
        <div class="line"/>
        <button class="card" @click="go('editing')"> 
          <p class="diary-time">{{ e.info }}</p>
          <p id="body">{{ e.text }}</p>
        </button>
      </div>
  </div>
</div>


</template>
<script setup lang="ts">
import { onMounted } from "vue";
import { useDiary } from "../scripts/useDiary.ts";
import { usePages } from "../scripts/usePages.ts";
import { ASSETS } from "../scripts/assets.ts";

const { go } = usePages(); /* 页面切换 */
const { entries, load } = useDiary();

onMounted(load);

</script>
<style scoped>
div#page { /* 页面 */
  --axis-x: 24px;   /* 时间轴横坐标 */
  --line-w: 3px;

  padding-left: 16px;
  padding-right: 16px;
  margin-bottom: 30px;
}

.act-bar > button {
  margin-left: 10px;
}

button.card {
  background-color: #fff;
  border-radius: 020px;
  padding: 15px;
  box-shadow: 10px 10px 20px rgba(0, 0, 0, 0.1);
  color: #444444;
}

.diary {
  font-family: "FengTang";
  white-space: pre-wrap;
  font-size: 18.5px;
  position: relative;

} p.diary-time {
  font-size: 15px;
  color: #555555;
} .card:active {
  background-color: #eee;
}

.diary #body { /* 正文部分 */
  line-height: 25px;
}

.line {
  position: relative;
  width: var(--line-w);
  height: 12px;
  background: #716082;
  margin-left: calc(var(--axis-x) - var(--line-w) / 2);  /* 线中心落在轴线上 */
}

.timeball {
  --time-ball: 25px;

  display: flex;
  position: relative;
  width: var(--time-ball);
  height: var(--time-ball);
  background-color: #716082;
  border-radius: var(--time-ball);
  transform: translate(-50%, 0)
}

#Time-indecator {
  display: flex;
  align-items: center;
  margin-left: var(--axis-x);
}
</style>