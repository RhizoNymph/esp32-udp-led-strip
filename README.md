# esp32-udp-led-strip
This is for driving an LED strip by receiving bytes over a UDP socket via WiFi.

You have to set the number of leds as well as your wifi SSID and password. 

Flash your board with: ```cargo espflash flash --release --monitor``` and note the IP that it prints.

Currently the way I use this is via TouchDesigner.
- Make a Color Ramp that is one pixel tall and NUM_LEDS pixels wide
- Add a UDP out TOP with the IP set to the IP of the board
- Add an OP Execute DAT with:
```
def onPostCook(changeOp):
	ramp = op("hsvadj1")

	colors = bytearray()
	for i in range(0,144):
		t = i/(144-1)
		sample = ramp.sample(x=i, y=0)
		colors.append(int(sample[0]*255))
		colors.append(int(sample[1]*255))
		colors.append(int(sample[2]*255))
	
	op("udpout1").sendBytes(colors)
	
	return
```

In pcb/schematic.png there is a PCB schematic and KiCad project folder. Will soon add footprints and trace layout to finish the custom PCB and also a CAD file for an enclosure to 3d print.

Roadmap:
- Full custom PCB and enclosure
- On-board audio analysis via microphone
- ArtNet for auto discovery so you don't need to get the IP on new networks
- Coordination with companion boards for synced multi-strip installations
