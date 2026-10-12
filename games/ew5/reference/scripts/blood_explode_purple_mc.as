package
{
   import Game.Manager.Effect.Hit.ClipAnim;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4324")]
   public dynamic class blood_explode_purple_mc extends ClipAnim
   {
      
      public function blood_explode_purple_mc()
      {
         super();
         addFrameScript(18,this.frame19);
      }
      
      internal function frame19() : *
      {
         stop();
      }
   }
}

