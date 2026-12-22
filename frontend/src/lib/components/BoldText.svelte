<script lang="ts">
    import { splitBold } from '$lib/utils/boldText';

    let { text }: { text: string } = $props();

    let parts = $derived(splitBold(text));
</script>

{#each parts as part, index (index)}{#if part.bold}<span class="font-semibold">{part.text}</span>{:else}{part.text}{/if}{/each}
