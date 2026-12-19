module Main (run) where

import Prelude

import Effect (Effect)
import Iris.Effect (class Has)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Environment ((&))
import Logging (Logger(..), logLine)

newtype Clock = Clock Int

newtype Label value = Label value

handle :: forall services error. Has Logger services => Has Clock services => String -> Eff services error Unit
handle request = do
  Clock now <- Eff.service @Clock
  logLine (show now <> " " <> request)

labelled
  :: forall @value services error
   . Show value
  => Has (Label value) services
  => Has Logger services
  => Eff services error Unit
labelled = do
  Label value <- Eff.service @(Label value)
  logLine (show value)

run :: (String -> Effect Unit) -> Effect Unit
run write = void do
  Eff.launch { onUncaught: write } $ Eff.provide (Clock 12 & Logger write & Label true) do
    handle "first"
    labelled @Boolean
