module Main where

broken r = r { "\q" = 1 }

clean :: Int
clean =
  let
    two = 2
  in
    two
