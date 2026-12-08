<template>
  <section class="rounded-md bg-[#16161d] px-5 py-4 text-white shadow-lg">
    <h2 class="mb-3 text-lg font-extrabold text-[#fb7185]">Top likes</h2>
    <ol class="grid gap-2">
      <li v-for="row in rows" :key="row.rank" class="flex items-center gap-3">
        <span class="w-6 shrink-0 text-center font-extrabold text-[#fda4af]">{{ row.rank }}</span>
        <img v-if="row.avatarUrl" :src="row.avatarUrl" alt="" referrerpolicy="no-referrer" class="h-8 w-8 shrink-0 rounded-full object-cover" />
        <span class="min-w-0 flex-1 truncate">{{ row.name }}</span>
        <span class="font-bold">x{{ row.count }}</span>
      </li>
    </ol>
    <p v-if="degraded" class="mt-2 text-xs text-[#fbbf24]">Ranking incomplete</p>
  </section>
</template>
