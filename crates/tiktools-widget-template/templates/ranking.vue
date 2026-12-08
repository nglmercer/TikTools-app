<template>
  <section class="rounded-md bg-[#16161d] px-5 py-4 text-white shadow-lg">
    <h2 class="mb-3 text-lg font-extrabold text-[#fb7185]">Ranking</h2>
    <p v-if="paused" class="mb-2 text-xs text-[#fbbf24]">Paused</p>
    <ol class="grid gap-2">
      <li v-for="row in rows" :key="row.rank" class="relative flex items-center gap-3 overflow-hidden rounded-lg px-2 py-1">
        <span class="w-6 shrink-0 text-center font-extrabold">{{ row.rank }}</span>
        <img v-if="row.avatarUrl" :src="row.avatarUrl" alt="" referrerpolicy="no-referrer" class="h-8 w-8 shrink-0 rounded-full object-cover" />
        <span class="min-w-0 flex-1 truncate">{{ row.label }}</span>
        <span class="text-xs text-[#ffffff80]">{{ row.percent }}</span>
        <span class="font-extrabold">{{ row.score }}</span>
        <span class="absolute bottom-0 left-0 h-0.5 bg-[#fb7185]" :style="'width:' + row.percent" />
      </li>
    </ol>
  </section>
</template>
