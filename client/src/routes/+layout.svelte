<script lang="ts">
	// import favicon from '#lib/assets/favicon.svg';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

<svelte:head>
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
	<!-- <link rel="icon" href={favicon} /> -->
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
    <link href="https://fonts.googleapis.com/css2?family=Noto+Sans:ital,wght@0,100..900;1,100..900&display=swap" rel="stylesheet">

    <title>ESE Taiko Index</title>

    <style>
        body {
            background-color: #31353D;
            font-family: 'Noto Sans', sans-serif;
        }
    </style>
</svelte:head>

{@render children()}
