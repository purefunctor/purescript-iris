module Main where

type Recursive a = Array (Recursive a)

newtype Wrapper a = Wrapper (Recursive a)

type role Wrapper representational
