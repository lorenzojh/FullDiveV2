async function update(message="status"){
  try{const state=await chrome.runtime.sendMessage(message);document.getElementById("status").textContent=state.status;}
  catch(e){document.getElementById("status").textContent=e.message;}
}
document.getElementById("connect").addEventListener("click",async()=>{await update("connect");setTimeout(update,800);});update();
