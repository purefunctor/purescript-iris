module Main where

unguardedThenGuarded :: Int
unguardedThenGuarded = 1
unguardedThenGuarded | true = 2

guardedThenTwo :: Int
guardedThenTwo | false = 1
guardedThenTwo = 2
guardedThenTwo = 3

guardedFallback :: Int
guardedFallback | false = 1
guardedFallback = 2
