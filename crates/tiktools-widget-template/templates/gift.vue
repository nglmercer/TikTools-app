<template>
  <div class="flex items-center gap-4 rounded-md bg-[#16161d] px-5 py-4 text-white shadow-lg">
    <img v-if="giftIconUrl" :src="giftIconUrl" alt="" referrerpolicy="no-referrer" class="h-20 w-20 shrink-0 rounded-md object-contain" />
    <div class="min-w-0">
      <p class="truncate text-2xl font-extrabold">{{ name }}</p>
      <p class="text-lg text-[#ffffffcc]">sent {{ gift }}</p>
      <p class="text-sm text-[#ffffff80]">{{ diamonds }} diamonds</p>
    </div>
    <span class="ml-auto shrink-0 text-2xl font-extrabold text-[#f5c518]">x{{ count }}</span>
  </div>
</template>
