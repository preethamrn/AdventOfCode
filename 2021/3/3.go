// https://adventofcode.com/2021/day/3

package main

import (
	"fmt"
	"io/ioutil"
	"strconv"
	"strings"
)

const (
	testInput = "test.txt"
	mainInput = "main.txt"
)

func part1(nums []int, l int) int {
	g, e := 0, 0
	for i := 0; i < l; i++ {
		count := 0
		for j, n := range nums {
			if n&1 != 0 {
				count++
			}
			nums[j] >>= 1
		}
		if count > len(nums)/2 {
			g |= 1 << i
		} else {
			e |= 1 << i
		}
	}
	return g * e
}

func part2(nums []int, l int) int {
	o2 := findRating(nums, l-1, 1)
	co2 := findRating(nums, l-1, 0)
	return o2 * co2
}

func findRating(nums []int, l int, t int) int {
	if len(nums) == 0 {
		return 0
	}
	if len(nums) == 1 {
		return nums[0]
	}
	var ones, zeros []int
	for _, n := range nums {
		if n&(1<<l) != 0 {
			ones = append(ones, n)
		} else {
			zeros = append(zeros, n)
		}
	}
	var next []int
	if len(ones) >= len(zeros) {
		if t == 0 {
			// c02
			next = zeros
		} else {
			// o2
			next = ones
		}
	} else {
		if t == 0 {
			next = ones
		} else {
			next = zeros
		}
	}

	return findRating(next, l-1, t)
}

func main() {
	bs, _ := ioutil.ReadFile(mainInput)
	s := string(bs)
	lines := strings.Split(s, "\n")

	nums := []int{}
	length := 0
	for _, line := range lines {
		length = len(line)
		num, _ := strconv.ParseInt(line, 2, 32)
		nums = append(nums, int(num))
	}

	nums2 := make([]int, len(nums))
	copy(nums2, nums)
	fmt.Println(part1(nums, length))
	fmt.Println(part2(nums2, length))
}
