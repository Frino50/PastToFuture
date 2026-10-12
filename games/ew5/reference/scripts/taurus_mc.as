package
{
   import Game.System.GameObject.Character.Taurus;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2179")]
   public dynamic class taurus_mc extends Taurus
   {
      
      public function taurus_mc()
      {
         super();
         addFrameScript(39,this.frame40,79,this.frame80,138,this.frame139,158,this.frame159,169,this.frame170,179,this.frame180,205,this.frame206,260,this.frame261);
      }
      
      internal function frame40() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame80() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame139() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame159() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame170() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame180() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame206() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame261() : *
      {
         stop();
      }
   }
}

