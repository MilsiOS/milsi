<script setup lang="ts">
import { useSidebar } from 'vitepress/theme-without-fonts'
import { useData } from 'vitepress'
import { computed } from 'vue'

const { page } = useData()
const { sidebarGroups } = useSidebar()

const section = computed(() => {
  const path = `/${page.value.relativePath.replace(/(index)?\.md$/, '')}`
  return sidebarGroups.value.find((group) => group.items?.some((item) => item.link === path))?.text
})
</script>

<template>
  <p v-if="section" class="section-label">{{ section }}</p>
</template>
