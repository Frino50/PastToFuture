package
{
   import Game.Manager.Effect.Hit.ClipAnim;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4304")]
   public dynamic class blood_explode_mc extends ClipAnim
   {
      
      public function blood_explode_mc()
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

