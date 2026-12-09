import { StrictMode, useRef, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import init, { process_inputs, MovementDirections, ProjectileDirections, serialise_inp, update_state_serv } from "./simulation_pkg/simulation.js"

await init();


function Main() {
    const TICKRATE = 30;
    const movementDir = useRef(MovementDirections.Right);
    const projectileDir = useRef(ProjectileDirections.Forwards);
    const latencyRollingAvg = useRef(null);
    if (latencyRollingAvg.current === null) {
        latencyRollingAvg.current = new Array(10);
    }
    const lastQueriesIndex = useRef(0);
    const lastQueriesTimes = useRef(null);
    if (lastQueriesTimes.current === null) {
        lastQueriesTimes.current = new Array(1024);
    }
    const socket = useRef(null);
    if (socket.current === null) {
        socket.current = new WebSocket(`ws://${import.meta.env.VITE_SERVER_IP}:8080`);
    }
    const serverResp = useRef(null);
    const [alive, setAlive] = useState(true);
    useEffect(() => {
        if (!alive) return;
        function handleSocketMessage(e) {
            console.log(`Server sent : ${e.data}`);
            serverResp.current = e.data;
            const data = JSON.parse(e.data);
            if (data.state.player.id === -1) {
                setAlive(false);
            };
            latencyRollingAvg.current.pop();
            latencyRollingAvg.current.unshift(performance.now() - lastQueriesTimes.current[data.packet_id]);
        } 

        function handleSocketClose(e) {
            console.log("CLOSED THE CONNECTION");
        }

        function handleSocketOpen(e) {
            console.log(`Server connected : ${e}`);
        }

        function handleSocketError(e) {
            console.log(e);
            alert("Error connecting to the server.");
        }

        socket.current.addEventListener("message", handleSocketMessage);
    
        socket.current.addEventListener("close", handleSocketClose);
    
        socket.current.addEventListener("open", handleSocketOpen);

        socket.current.addEventListener("error", handleSocketError); 

        return (() => {
            socket.current.removeEventListener("message", handleSocketMessage);
            socket.current.removeEventListener("open", handleSocketOpen);
            socket.current.removeEventListener("close", handleSocketClose);
            socket.current.removeEventListener("error", handleSocketError);
            socket.current.close();
            console.log("CLOSED SOCKET");
            console.log(socket.current);
        })
    }, [alive])


    useEffect(() => {
        if (!alive) return;
        function handleKeyUp(e) {
            switch (e.key) {
                case (" ") :
                    projectileDir.current = (projectileDir.current == ProjectileDirections.Backwards ? ProjectileDirections.Forwards : ProjectileDirections.Backwards);
                    break;
            };
        }
        addEventListener("keyup", handleKeyUp);
        return () => removeEventListener("keyup", handleKeyUp);
    }, [alive])


    useEffect(() => {
        if (!alive) return;
        function handleKeyDown(e) {
            switch (e.key) {
                case ("w") :
                case ("W") :
                case ("ArrowUp") :
                    movementDir.current = MovementDirections.Up;                    
                    break;
                case ("ArrowDown") :
                case ("s") : 
                case ("S") :
                    movementDir.current = MovementDirections.Down;
                    break;
                case ("a") :
                case ("A") :
                case ("ArrowLeft") :
                    movementDir.current = MovementDirections.Left;
                    break;
                case ("d") :
                case ("D") : 
                case ("ArrowRight") : 
                movementDir.current = MovementDirections.Right;
                break;
            };
        } 
        addEventListener("keydown", handleKeyDown);   
        return () => removeEventListener("keydown", handleKeyDown);
    }, [alive])

    async function tick_update() {
        if (!alive) return;
        if (socket.current.readyState !== socket.current.OPEN) return;
        console.log("CALLED");
        
        console.log(lastQueriesIndex.current);
        lastQueriesTimes.current[lastQueriesIndex.current] = performance.now();
        socket.current.send(serialise_inp(movementDir.current, projectileDir.current, lastQueriesIndex.current));
        lastQueriesIndex.current = (lastQueriesIndex.current + 1) % lastQueriesTimes.current.length;
        
        if (serverResp.current) update_state_serv(serverResp.current); // Note this doesn't wait for the latest server response.
        process_inputs(movementDir.current, projectileDir.current, latencyRollingAvg.current);
    }

    useEffect( () => {
        if (!alive) return;
        const id = setInterval(() => tick_update(), 1000 / TICKRATE);
        return () => clearInterval(id);
    }, [alive])

    return (
        <>
            <canvas id="canvas" height="500" width="500"></canvas>
            {!alive && <p> GAME OVER </p>}
        </>
    )
}
console.log(document.getElementById("root"));
const root = createRoot(document.getElementById("root"));
root.render(
    <Main/>
)