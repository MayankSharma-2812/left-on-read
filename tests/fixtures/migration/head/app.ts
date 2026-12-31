const token=localStorage.getItem("authToken"); if(token){localStorage.setItem("auth_token", token);localStorage.removeItem("authToken")}
