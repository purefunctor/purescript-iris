module Main where

import Prelude

class Scale a where
  scale :: Int -> Int -> a

instance Scale Int where
  scale factor n = factor * n

class Distance a where
  micrometers :: Int -> a
  millimeters :: Int -> a
  centimeters :: Int -> a
  meters :: Int -> a
  kilometers :: Int -> a
  inches :: Int -> a
  feet :: Int -> a
  yards :: Int -> a
  miles :: Int -> a
  nauticalMiles :: Int -> a

instance Scale a => Distance a where
  micrometers = scale 1
  millimeters = scale 1000
  centimeters = scale 10000
  meters = scale 1000000
  kilometers = scale 1000000000
  inches = scale 25400
  feet = scale 304800
  yards = scale 914400
  miles = scale 1609344000
  nauticalMiles = scale 1852000000

distance :: Int -> Int
distance = feet
