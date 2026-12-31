function readCart() {
  return JSON.parse(localStorage.getItem("savedCart") ?? "[]")
}

function readSession() {
  return localStorage.getItem("shopSession")
}
