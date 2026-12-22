<script setup>
import { computed, ref } from 'vue';
import Page from '../components/Page.vue';
import Row from '../components/Row.vue';
import Section from '../components/Section.vue';
import Segmented from '../components/Segmented.vue';
import { CAT_ICONS, deviceCategory } from '../labels.js';
import { state } from '../store.js';

const tab = ref('thermal');
const filter = ref('all');
const FILTERS = [['all', '全部'], ['cpu', 'CPU'], ['gpu', 'GPU'], ['charge', '充电'], ['other', '其他']];
const GROUP = { cpu: 'cpu', core: 'cpu', gpu: 'gpu', charge: 'charge', wireless: 'charge' };

const items = computed(() =>
  (state.logs?.thermal ?? [])
    .map((x) => ({ ...x, cat: deviceCategory(x.device) }))
    .filter((x) => filter.value === 'all' || (GROUP[x.cat] ?? 'other') === filter.value)
    .slice(0, 120),
);
</script>

<template>
  <Page title="日志">
    <div class="tabs"><Segmented v-model="tab" :options="[['thermal', '温控动作'], ['module', '模块日志']]" /></div>
    <p v-if="!state.logs" class="placeholder">正在读取…</p>
    <template v-else-if="tab === 'thermal'">
      <div class="tabs"><Segmented v-model="filter" :options="FILTERS" /></div>
      <Section v-if="items.length">
        <Row v-for="(x, i) in items" :key="i" :icon="CAT_ICONS[x.cat]" :title="x.rule" mono :summary="`${x.device} → ${x.value}`">
          <template #end><div class="log-meta"><b>{{ x.reading }}</b><span>{{ x.time.split(' ')[1] }}</span></div></template>
        </Row>
      </Section>
      <p v-else class="placeholder">暂无记录</p>
    </template>
    <Section v-else-if="state.logs.module.length"><pre class="log-text">{{ state.logs.module.join('\n') }}</pre></Section>
    <p v-else class="placeholder">暂无日志</p>
  </Page>
</template>
