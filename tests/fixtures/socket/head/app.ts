import {io} from "socket.io-client";const socket=io();socket.on("sale",fn);socket.emit("sale")
