package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class Bomber extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function Bomber()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         remove();
      }
      
      public function init(param1:*, param2:*, param3:*, param4:int = 0, param5:String = "unit", param6:String = "ally") : *
      {
         setup(this,param1,param2,param3,param4,param5,param6);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(isPaused() == false)
         {
            if(this.currentFrame == 62)
            {
               setDead();
            }
            if(this.currentFrame == 106)
            {
               if(setHitTest(this,this.boxHit,3,1,"fly",1,2,0))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.strikeEffect(clip.x - 15,clip.y - 30,1,-1);
                  }
                  else
                  {
                     mGF.effectMgr.strikeEffect(clip.x + 15,clip.y - 30,1,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_strike3",0.3);
               }
            }
            if(this.currentFrame >= 76 && this.currentFrame <= 101)
            {
               setDashMove(5);
            }
            if(this.currentFrame == 113)
            {
               mGF.soundMgr.playSoundEffect("hit_explode",0.5);
            }
            update();
         }
         if(isEnableDestroy())
         {
            this.destroy();
         }
      }
   }
}

