module Main where

data Color = Red | Green | Blue

data Shape = Circle Color | Square Color | Triangle | Hexagon | Pentagon

repeated :: Shape -> Int
repeated = case _ of
  Circle Red -> 0
  Square _ -> 1
  Circle Red -> 2
  Circle _ -> 3
  Square Green -> 4
  Triangle -> 5

afterWildcard :: Shape -> Color -> Int
afterWildcard shape color = case shape, color of
  Triangle, _ -> 0
  _, Red -> 1
  Circle _, Red -> 2
  Circle _, Green -> 3
  Hexagon, Blue -> 4
  Pentagon, Green -> 5
  Square Blue, Red -> 6

interleaved :: Shape -> Color -> Int
interleaved shape color = case shape, color of
  Hexagon, Red -> 0
  _, Green -> 1
  Triangle, Blue -> 2
  Square Red, _ -> 3
  Pentagon, _ -> 4
  Circle _, Red -> 5
  _, Green -> 6
  _, Blue -> 7
  Circle Red, Red -> 8
