module Main where

class Default a where
  def :: a

instance defaultInt :: Default Int where
  def :: Int
