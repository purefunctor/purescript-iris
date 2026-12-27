module Main where

class Default a where
  def :: a

instance defaultInt :: Default Int where
  def :: Int
  def = 0

value :: Int
value = let
  local :: Int
  local = def
  in local
