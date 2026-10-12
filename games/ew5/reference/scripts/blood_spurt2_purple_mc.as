package
{
   import Game.Manager.Effect.Hit.BloodSpurt;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4260")]
   public dynamic class blood_spurt2_purple_mc extends BloodSpurt
   {
      
      public function blood_spurt2_purple_mc()
      {
         super();
         addFrameScript(13,this.frame14);
      }
      
      internal function frame14() : *
      {
         stop();
      }
   }
}

