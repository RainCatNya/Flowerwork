<script setup lang="ts">
import { useDiary } from "../scripts/useDiary";

const { entries } = useDiary();
</script>

<template>
  <div class="root">
    <div class="diary" v-for="e in entries" :key="e.timestamp">
      <div class="line"></div>
      <div class="card">
        <p class="diary-time">{{ e.info }}</p>
        <p class="diary-body">{{ e.text }}</p>
      </div>
    </div>
  </div>
</template>

<style scoped>
.root {
  padding-left: 16px;
  padding-right: 16px;
  margin-bottom: 30px;
}

div.card {
  background-color: #303030;
  border-radius: 17px;
  padding: 15px;
}

.diary {
  font-family: "FengTang";
  white-space: pre-wrap;
} p.diary-time {
  font-size: 14px;
  color: #999999;
  margin-bottom: 7px;
}

.line {
  position: relative;
  width: 2px;
  height: 40px;
  background: #303030;
  left: 10%
}
</style>
