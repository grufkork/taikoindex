<script lang="ts">
	// import favicon from '#lib/assets/favicon.svg';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

<svelte:head>
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
	<!-- <link rel="icon" href={favicon} /> -->
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link rel="preconnect" href="https://fonts.gstatic.com">
    <link href="https://fonts.googleapis.com/css2?family=Inter:ital,opsz,wght@0,14..32,100..900;1,14..32,100..900&display=swap" rel="stylesheet">

    <title>Tank Tactics</title>

    <style>
    </style>
</svelte:head>

{@render children()}
