module Main where

import Prelude

import Record.Unsafe (unsafeGet)
import Unsafe.Coerce (unsafeCoerce)

alias :: forall a. a -> a
alias = unsafeCoerce

total :: Int
total = alias (\x -> x + 3) 17

partial :: (Int -> Int) -> Int -> Int
partial g = alias (\x y -> x - y) (g 3)

get :: String -> { run :: Int -> Int -> Int } -> Int -> Int -> Int
get = unsafeGet

invoke :: (Int -> Int) -> { run :: Int -> Int -> Int } -> Int
invoke g r = get "run" r (g 1) (g 2)
