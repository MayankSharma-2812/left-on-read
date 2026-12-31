from celery import Celery
app=Celery()
@app.task(queue="mail")
def run(): pass
