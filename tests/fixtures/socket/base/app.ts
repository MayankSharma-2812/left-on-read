import {io} from "socket.io-client";const socket=io();socket.on("order",fn);socket.emit("order")
