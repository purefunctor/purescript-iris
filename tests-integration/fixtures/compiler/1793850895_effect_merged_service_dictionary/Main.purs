module Main (run) where

import Prelude

import Effect (Effect)
import Iris.Effect (class Has)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Logging (Logger(..), logLine)

newtype Clock = Clock Int

newtype Label value = Label value

handle :: forall error services. Has Logger services => Has Clock services => String -> Eff error services Unit
handle request = do
  Clock now <- Eff.service @Clock
  logLine (show now <> " " <> request)

labelled
  :: forall @value error services
   . Show value
  => Has (Label value) services
  => Has Logger services
  => Eff error services Unit
labelled = do
  Label value <- Eff.service @(Label value)
  logLine (show value)

run :: (String -> Effect Unit) -> Effect Unit
run write = void do
  Eff.launch { onUncaught: write } { clock: Clock 12, log: Logger write, label: Label true } do
    handle "first"
    labelled @Boolean
