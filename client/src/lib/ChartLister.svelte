<script lang="ts">
    // < 500kB/1000 songs, about 85kB/1000 when compressed
    import { untrack } from "svelte";

    const INITIAL_VISIBLE_CHARTS = 100;

    let charts: null | Chart[] = $state.raw(null);
    let filtered_charts: null | Chart[] = $state(null);
    let status = $state("Fetching charts...");

    let visibleChartCount = $state(INITIAL_VISIBLE_CHARTS);
    let scrollTrigger = $state<HTMLDivElement | null>(null);
    $effect(() => {
        if(!scrollTrigger) return;
        let observer = new IntersectionObserver((entries) => {
            if(entries[0].isIntersecting && filtered_charts && visibleChartCount < filtered_charts.length){
                visibleChartCount += 100;
            }
        }, {rootMargin: "0px 0px 200px 0px"});
        observer.observe(scrollTrigger!);
        return () => observer.disconnect();
    });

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

    const collator = new Intl.Collator(undefined, { sensitivity: "base" });
    const dateFormatter = new Intl.DateTimeFormat(undefined, { dateStyle: "short" });


    let sortings: Record<string, number[]> = {};

    let filter = $state({
        freetext: "",

        title: "",
        titleja: "",
        titleen: "",
        subtitle: "",
        subtitleja: "",
        subtitleen: "",
        maker: "",
        category: "",

        sorting: "created",
        reverseSort: false,
    });

    let columns: Record<string, boolean> = $state({
        creation_time: true,
        modification_time: false,
        title: true,
        titleen: false,
        titleja: false,
        subtitle: true,
        subtitleen: false,
        subtitleja: false,
        maker: true,
        bpm: false,
        category: true,
        courses: true,
    });

    let columnsPretty = [
        ["title", "Title"],
        ["titleen", "Title (EN)"],
        ["titleja", "Title (JA)"],
        ["subtitle", "Subtitle"],
        ["subtitleen", "Subtitle (EN)"],
        ["subtitleja", "Subtitle (JA)"],
        ["maker", "Maker"],
        ["courses", "Courses"],
        ["bpm", "BPM"],
        ["category", "Category"],
        ["creation_time", "Created"],
        ["modification_time", "Updated"],
    ];

    let nanToNeg1 = (x: number) => isNaN(x) ? -1 : x;

    class Chart {
        preview: null | string = null;
        link: string;

        creation_time: number;
        modification_time: number;

        title: string;
        titleen: string;
        titleja: string;
        subtitle: string;
        subtitleen: string;
        subtitleja: string;
        maker: string;
        bpm: number;
        category: string;
        
        easy: number;
        normal: number;
        hard: number;
        oni: number;
        ura: number;

        easy_nps: number;
        normal_nps: number;
        hard_nps: number;
        oni_nps: number;
        ura_nps: number;
        

        isPlaying = $state(false);
        

        constructor(line: string){
            let parts = line.split('\t');

            if (parts[0] != ""){
                this.preview = parts[0];
            }
            this.link = parts[1];

            this.creation_time = parseInt(parts[2]);
            this.modification_time = parseInt(parts[3]);

            this.title = parts[4];
            this.titleen = parts[5];
            this.titleja = parts[6];
            this.subtitle = parts[7];
            this.subtitleen = parts[8];
            this.subtitleja = parts[9];
            this.maker = parts[10];
            this.bpm = parseFloat(parts[11]);
            this.category = parts[12];

            this.easy = nanToNeg1(parseInt(parts[13]));
            this.easy_nps = nanToNeg1(parseFloat(parts[14]));
            this.normal = nanToNeg1(parseInt(parts[15]));
            this.normal_nps = nanToNeg1(parseFloat(parts[16]));
            this.hard = nanToNeg1(parseInt(parts[17]));
            this.hard_nps = nanToNeg1(parseFloat(parts[18]));
            this.oni = nanToNeg1(parseInt(parts[19]));
            this.oni_nps = nanToNeg1(parseFloat(parts[20]));
            this.ura = nanToNeg1(parseInt(parts[21]));
            this.ura_nps = nanToNeg1(parseFloat(parts[22]));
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


                sortings["title"] = chartlist.toSorted((a,b) => collator.compare(a[1].title, b[1].title) ).map(([idx, _]) => idx);
                sortings["subtitle"] = chartlist.toSorted((a,b) => collator.compare(a[1].subtitle, b[1].subtitle) ).map(([idx, _]) => idx);
                sortings["maker"] = chartlist.toSorted((a,b) => collator.compare(a[1].maker, b[1].maker) ).map(([idx, _]) => idx);
                sortings["created"] = chartlist.toSorted((a, b) => b[1].creation_time - a[1].creation_time).map(([idx, _]) => idx);
                sortings["updated"] = chartlist.toSorted((a, b) => b[1].modification_time - a[1].modification_time).map(([idx, _]) => idx);
                sortings["bpm"] = chartlist.toSorted((a, b) => a[1].bpm - b[1].bpm).map(([idx, _]) => idx);

                sortings["easy"] = chartlist.toSorted((a, b) => a[1].easy - b[1].easy).map(([idx, _]) => idx).reverse();
                sortings["normal"] = chartlist.toSorted((a, b) => a[1].normal - b[1].normal).map(([idx, _]) => idx).reverse();
                sortings["hard"] = chartlist.toSorted((a, b) => a[1].hard - b[1].hard).map(([idx, _]) => idx).reverse();
                sortings["oni"] = chartlist.toSorted((a, b) => a[1].oni - b[1].oni).map(([idx, _]) => idx).reverse();
                sortings["ura"] = chartlist.toSorted((a, b) => a[1].ura - b[1].ura).map(([idx, _]) => idx).reverse();

                charts = chartlist.map(([_, chart]) => chart);
                console.log(charts);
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
            filtered_charts = sortings[filter.sorting].map(idx => charts![idx]).filter(chart => {
                    if(filter.freetext != ""){
                        if (!(chart.title.toLowerCase().includes(filter.freetext.toLowerCase()) || chart.subtitle.toLowerCase().includes(filter.freetext.toLowerCase()))){
                            return false;
                        }
                    }
                    if(filter.title != ""){
                        if (!chart.title.toLowerCase().includes(filter.title.toLowerCase())){
                            return false;
                        }
                    }
                    if(filter.titleen != ""){
                        if (!chart.titleen.toLowerCase().includes(filter.titleen.toLowerCase())){
                            return false;
                        }
                    }
                    if(filter.titleja != ""){
                        if (!chart.titleja.toLowerCase().includes(filter.titleja.toLowerCase())){
                            return false;
                        }
                    }
                    if(filter.subtitle != ""){
                        if (!chart.subtitle.toLowerCase().includes(filter.subtitle.toLowerCase())){
                            return false;
                        }
                    }
                    if(filter.subtitleen != ""){
                        if (!chart.subtitleen.toLowerCase().includes(filter.subtitleen.toLowerCase())){
                            return false;
                        }
                    }
                    if(filter.subtitleja != ""){
                        if (!chart.subtitleja.toLowerCase().includes(filter.subtitleja.toLowerCase())){
                            return false;
                        }
                    }
                    if(filter.maker != ""){
                        if (!chart.maker.toLowerCase().includes(filter.maker.toLowerCase())){
                            return false;
                        }
                    }
                    if(filter.category != ""){
                        if (!chart.category.toLowerCase().includes(filter.category.toLowerCase())){
                            return false;
                        }
                    }
                    return true
                }
            );
            if(filter.reverseSort){
                untrack(() => {
                    filtered_charts!.reverse();
                });
            }
            visibleChartCount = INITIAL_VISIBLE_CHARTS;

        }
    });
</script>

<style>
    #content{
        color: white;
    }

    a {
        color: #6bdb51;
    }

    table{
        border-collapse: separate;
        border-spacing: 0px 0px;
    }

    .playButton {
        background: none;
        border: 1px solid gray;
        cursor: pointer;
        font-size: 1.1em;
        height: 1.5em;
        width: 1.5em;
        background-color: #eee;
    }

    .category{
        display: inline-block;
        width: fit-content;
        padding: 0.4em;
        margin: 0.2em;
        cursor: pointer;
        background-color: #222222;
        border-radius: 0.3em;
    }

    .category:hover{
        background: #dddddd;
    }

    .category.active{
        color: #6bdb51;

    }

    .category.inactive{
        color: #666;
    }

    td {
        max-width: 25vw;
        padding-left: 0.3em;
        padding-right: 0.3em;
    }

    .column {
        border-left: 1px solid gray;
    }

    tbody tr:nth-child(odd) {
        background-color: #222;
    }

    .notespersecond {
        color: #aaa;
        font-size: 0.8em;
    }
</style>


<div id="content">
    {#if charts}
        <audio bind:this={audio}></audio>
        <i>ese.tjadataba.se Chart Index &nbsp; <a href="https://github.com/grufkork/taikoindex">Source</a></i><br/>
        
        {#each columnsPretty as [column, pretty]}
            <span class="category {columns[column]?'active':'inactive' }" onclick={() => columns[column] = !columns[column]}>
                {pretty}
            </span>
        {/each}<br/>
        <input type="text" 
            placeholder="Search all fields" 
            bind:value={filter.freetext}
        />
        Sorting: <select bind:value={filter.sorting}>
            {#each Object.keys(sortings) as sorting}
                <option value={sorting}>{sorting}</option>
            {/each}
        </select>
        <input type="checkbox" bind:checked={filter.reverseSort} /> Reverse Sort<br/>
        <table>
            <thead>
                <tr>
                    <th></th>
                    <th></th>
                    {#if columns.title}<th class="column">Title</th>{/if}
                    {#if columns.titleen}<th class="column">Title (EN)</th>{/if}
                    {#if columns.titleja}<th class="column">Title (JA)</th>{/if}
                    {#if columns.subtitle}<th class="column">Subtitle</th>{/if}
                    {#if columns.subtitleen}<th class="column">Subtitle (EN)</th>{/if}
                    {#if columns.subtitleja}<th class="column">Subtitle (JA)</th>{/if}
                    {#if columns.category}<th class="column">Category</th>{/if}
                    {#if columns.maker}<th class="column">Maker</th>{/if}
                    {#if columns.courses}
                        <th class="column">Ezy</th>
                        <th class="column">Nrm</th>
                        <th class="column">Hrd</th>
                        <th class="column">Oni</th>
                        <th class="column">Ura</th>
                    {/if}
                    {#if columns.bpm}<th class="column">BPM</th>{/if}
                    {#if columns.creation_time}<th class="column">Created</th>{/if}
                    {#if columns.modification_time}<th class="column">Updated</th>{/if}
                </tr>
                <tr>
                    <th></th>
                    <th></th>
                    {#if columns.title}<th class="column"><input type="text" placeholder="Filter" bind:value={filter.title} /></th>{/if}
                    {#if columns.titleen}<th class="column"><input type="text" placeholder="Filter" bind:value={filter.titleen} /></th>{/if}
                    {#if columns.titleja}<th class="column"><input type="text" placeholder="Filter" bind:value={filter.titleja} /></th>{/if}
                    {#if columns.subtitle}<th class="column"><input type="text" placeholder="Filter" bind:value={filter.subtitle} /></th>{/if}
                    {#if columns.subtitleen}<th class="column"><input type="text" placeholder="Filter" bind:value={filter.subtitleen} /></th>{/if}
                    {#if columns.subtitleja}<th class="column"><input type="text" placeholder="Filter" bind:value={filter.subtitleja} /></th>{/if}
                    {#if columns.category}<th class="column"><input type="text" placeholder="Filter" bind:value={filter.category} /></th>{/if}
                    {#if columns.maker}<th class="column"><input type="text" placeholder="Filter" bind:value={filter.maker} /></th>{/if}
                    {#if columns.courses}
                        <th class="column"><span class="notespersecond">N/s</span></th>
                        <th class="column"><span class="notespersecond">N/s</span></th>
                        <th class="column"><span class="notespersecond">N/s</span></th>
                        <th class="column"><span class="notespersecond">N/s</span></th>
                        <th class="column"><span class="notespersecond">N/s</span></th>
                    {/if}
                    {#if columns.bpm}<th class="column"></th>{/if}
                    {#if columns.creation_time}<th class="column"></th>{/if}
                    {#if columns.modification_time}<th class="column"></th>{/if}
                </tr>
            </thead>
            <tbody>
            {#each filtered_charts?.slice(0, visibleChartCount) as chart (chart)}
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
                    <td><a target="_blank" rel="noopener noreferrer" href="https://ese.tjadataba.se/{chart.link}">DL</a></td>
                    {#if columns.title}<td class="column">{chart.title}</td>{/if}
                    {#if columns.titleen}<td class="column">{chart.titleen}</td>{/if}
                    {#if columns.titleja}<td class="column">{chart.titleja}</td>{/if}
                    {#if columns.subtitle}<td class="column">{chart.subtitle}</td>{/if}
                    {#if columns.subtitleen}<td class="column">{chart.subtitleen}</td>{/if}
                    {#if columns.subtitleja}<td class="column">{chart.subtitleja}</td>{/if}
                    {#if columns.category}<td class="column">{chart.category}</td>{/if}
                    {#if columns.maker}<td class="column">{chart.maker}</td>{/if}
                    {#if columns.courses}
                        <!-- <td class="column">{chart.easy == -1 ? "" : chart.easy + " " + chart.easy_nps.toFixed(1)}</td> -->
                        <td class="column">{#if chart.easy  != -1} {chart.easy} <span class="notespersecond">{chart.easy_nps.toFixed(1)}</span> {/if}</td>
                        <td class="column">{#if chart.normal != -1} {chart.normal} <span class="notespersecond">{chart.normal_nps.toFixed(1)}</span> {/if}</td>
                        <td class="column">{#if chart.hard   != -1} {chart.hard} <span class="notespersecond">{chart.hard_nps.toFixed(1)}</span> {/if}</td>
                        <td class="column">{#if chart.oni    != -1} {chart.oni} <span class="notespersecond">{chart.oni_nps.toFixed(1)}</span> {/if}</td>
                        <td class="column">{#if chart.ura    != -1} {chart.ura} <span class="notespersecond">{chart.ura_nps.toFixed(1)}</span> {/if}</td>
                    {/if}
                    {#if columns.bpm}<td class="column">{chart.bpm}</td>{/if}
                    {#if columns.creation_time}<td class="column">{dateFormatter.format(new Date(chart.creation_time * 1000))}</td>{/if}
                    {#if columns.modification_time}<td class="column">{dateFormatter.format(new Date(chart.modification_time * 1000))}</td>{/if}
                </tr>
            {/each}
            </tbody>
        </table>
        <div style="width:100%;  text-align: center; border-top: 1px solid white;">END</div>
        <div bind:this={scrollTrigger}></div>

    {:else}
        <p>{status}</p>
    {/if}
</div>
