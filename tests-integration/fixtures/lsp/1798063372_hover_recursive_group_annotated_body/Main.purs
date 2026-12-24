module Main where

alpha = ((\n -> beta n) :: Int -> Int)
--      $

beta n = alpha n
