<script setup lang="ts">
import { useData, withBase } from 'vitepress'
import { computed, onMounted, ref, watch } from 'vue'

const { hash, localeIndex, page, theme } = useData()

const section = ref('')
const isRussian = computed(() => localeIndex.value === 'ru')

const target = computed(() => {
  const path = page.value.isNotFound ? '' : page.value.relativePath.replace(/(index)?\.md$/, '')
  return withBase(isRussian.value ? `/${path.replace(/^ru\//, '')}` : `/ru/${path}`) + section.value
})

onMounted(() => {
  watch(hash, (value) => (section.value = value), { immediate: true })
})
</script>

<template>
  <a
    class="language-switch"
    :class="{ 'is-russian': isRussian }"
    :href="target"
    :hreflang="isRussian ? 'en' : 'ru'"
    :lang="isRussian ? 'en' : 'ru'"
    :aria-label="theme.languageSwitchLabel"
    :title="theme.languageSwitchLabel"
  >
    <span class="language" aria-hidden="true">EN</span>
    <span class="language" aria-hidden="true">RU</span>
  </a>
</template>
