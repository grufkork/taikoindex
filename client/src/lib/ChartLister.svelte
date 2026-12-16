<script lang="ts">
    let charts: null | Chart[] = $state(null);
    let filtered_charts: null | Chart[] = $state(null);
    let status = $state("Fetching charts...");

    let activeChart: Chart | null = null;

    let audio = $state<HTMLAudioElement | null>(null);
    function unloadAudio(){
        audio!.pause();
        audio!.removeAttribute("src");
        audio!.load();
    }

    function playPreview(chart: Chart, previewHash: string){
        if(chart.isPlaying){
            chart.isPlaying = false;
            activeChart = null;
            unloadAudio();
        }else{
            if (activeChart){
                activeChart.isPlaying = false;
            }
            unloadAudio();
            audio!.src = "/preview/" + previewHash + ".ogg";
            audio!.play();
            activeChart = chart;
            chart.isPlaying = true;
        }
    }



    let sortings: Record<string, number[]> = $state({});

    let filter = $state({
        freetext: "",
        sorting: "subtitle",
    });

    class Chart {
        preview: null | string = null;
        link: string;

        title: string;
        titleen: string;
        titleja: string;
        subtitle: string;
        subtitleen: string;
        subtitleja: string;
        maker: string;
        bpm: number;
        

        isPlaying = $state(false);


        constructor(line: string){
            let parts = line.split('\t');

            if (parts[0] != ""){
                this.preview = parts[0];
            }
            this.link = parts[1];

            this.title = parts[2];
            this.titleen = parts[3];
            this.titleja = parts[4];
            this.subtitle = parts[5];
            this.subtitleen = parts[6];
            this.subtitleja = parts[7];
            this.maker = parts[8];
            this.bpm = parseFloat(parts[9]);
        }
    }

    async function fetchCharts(){
        try{
            const res = await fetch("/get_charts");
            
            if(res.ok){
                const text = await res.text();
                let lines = text.split("\n");

                let chartlist: [number, Chart][] = [];
                for(let i = 0; i < lines.length; i++){
                    chartlist.push([i, new Chart(lines[i])]);
                }

                sortings["title"] = chartlist.toSorted((a, b) => a[1].title.localeCompare(b[1].title)).map(([idx, _]) => idx);
                sortings["subtitle"] = chartlist.toSorted((a, b) => a[1].subtitle.localeCompare(b[1].subtitle)).map(([idx, _]) => idx);

                charts = chartlist.map(([_, chart]) => chart);
            }else{
                status = "Fetch chart error: " + res.status + " " + res.statusText;
            }
        }catch(e){
            console.error(e);
        }
    }

    fetchCharts();

    $effect(() => {
        if(charts != null){
            filtered_charts = sortings[filter.sorting].map(idx => charts[idx]).filter(chart => {
                    if(filter.freetext != ""){
                        if (!(chart.title.toLowerCase().includes(filter.freetext.toLowerCase()) || chart.subtitle.toLowerCase().includes(filter.freetext.toLowerCase()))){
                            return false;
                        }
                    }
                    return true
                }
            );

        }
    });
</script>

<style>
    .playButton {
        background: none;
        border: 1px solid gray;
        cursor: pointer;
        font-size: 1.5em;
        width: 1.5em;
        height: 1.5em;
    }
</style>


{#if charts}
    <audio bind:this={audio}></audio>
    <select bind:value={filter.sorting}>
        {#each Object.keys(sortings) as sorting}
            <option value={sorting}>{sorting}</option>
        {/each}
    </select>
    <input type="text" 
        placeholder="Filter charts..." 
        bind:value={filter.freetext}
    />
    <table>
        <thead>
            <tr>
                <th></th>
                <th>Title</th>
                <th>Subtitle</th>
            </tr>
        </thead>
        <tbody>
        {#each filtered_charts as chart}
            <tr>
                <td>
                    <button onclick={() => playPreview(chart, chart.preview!)} disabled={chart.preview == null} class="playButton {chart.isPlaying ? 'playing' : ''}">
                        {#if chart.isPlaying}
                            <span class="pauseIcon">■</span>
                        {:else}
                            <span class="playIcon">▶</span>
                        {/if}
                    </button>
                </td>
                <td><a href="https://ese.tjadataba.se/{chart.link}">DL</a></td>
                <td>{chart.title}</td>
                <td>{chart.subtitle}</td>
                <td>{chart.maker}</td>
            </tr>
        {/each}
        </tbody>
    </table>

{:else}
    <p>{status}</p>
{/if}
