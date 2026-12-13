module Main where

type Ignore a = String
type Identity a = a

run :: forall r. (forall s. s -> r) -> r
run callback = callback 0

erase :: forall a. a -> Array (Ignore a)
erase _ = []

keep :: forall a. a -> Array (Identity a)
keep x = [x]

direct = run erase
wrapped = run (\x -> erase x)
escape = run keep
