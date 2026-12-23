module Main where

type Person = { x :: Int }

class Chain a

instance Chain Int
else instance Chain Person
else instance Chain a
