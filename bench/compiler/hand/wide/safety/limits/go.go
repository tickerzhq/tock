package main

import (
	"fmt"
	"os"
	"strconv"
)

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	i := 0
	for n == 0 {
		i++
	}
	fmt.Println(n + 1)
}
