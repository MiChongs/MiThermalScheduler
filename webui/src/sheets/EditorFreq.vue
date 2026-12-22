<script setup>
import { computed } from 'vue';
import Pick from '../components/Pick.vue';
import Section from '../components/Section.vue';
import { clusterName, cpuRange, mhz } from '../labels.js';
import { state } from '../store.js';

const { draft } = defineProps({ draft: { type: Object, required: true } });
const clusters = computed(() => state.info.clusters);
const gpu = computed(() => state.info.gpu);

function floorOptions(c) {
  const cur = draft.cpuFloor[`cpu${c.first}`];
  const list = [...c.freqs].reverse();
  // 从其他设备导入的频率可能不在本机档位内
  if (cur && !list.includes(cur)) list.unshift(cur);
  return [[0, '不限制'], ...list.map((f) => [f, `${mhz(f)} MHz`])];
}
function setFloor(c, v) {
  if (v) draft.cpuFloor[`cpu${c.first}`] = v;
  else delete draft.cpuFloor[`cpu${c.first}`];
}
const gpuOptions = computed(() => {
  const list = gpu.value.freqs.map((f, i) => [i, `等级 ${i}（${Math.round(f / 1e6)} MHz）`]);
  const cur = draft.gpuMaxLevel;
  if (cur != null && cur >= list.length) list.push([cur, `等级 ${cur}`]);
  return [[null, '不限制'], ...list];
});
</script>

<template>
  <Section title="CPU 降频下限" hint="温控降频时不会低于此频率，不影响低电量保护。下限过高时，高温下将无法有效降温，请同时启用过热保护。">
    <Pick
      v-for="(c, i) in clusters"
      :key="c.policy"
      :title="clusterName(clusters, i)"
      :summary="`CPU ${cpuRange(c.cpus)}`"
      :options="floorOptions(c)"
      :model-value="draft.cpuFloor[`cpu${c.first}`] ?? 0"
      @update:model-value="setFloor(c, $event)"
    />
  </Section>
  <Section title="GPU" hint="等级越大频率越低。设置后，温控降频不会超过该等级。">
    <Pick title="最大降频等级" :options="gpuOptions" :model-value="draft.gpuMaxLevel ?? null" @update:model-value="draft.gpuMaxLevel = $event" />
  </Section>
</template>
