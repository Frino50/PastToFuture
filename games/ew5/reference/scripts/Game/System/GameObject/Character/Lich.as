package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class Lich extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function Lich()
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
            if(this.currentFrame == 81 || this.currentFrame == 96 || this.currentFrame == 101 || this.currentFrame == 106 || this.currentFrame == 117 || this.currentFrame == 122 || this.currentFrame == 127)
            {
               if(setHitTest(this,this.boxHit,5,0.2,"fly",1,3,0.6))
               {
                  if(isFaceLeft())
                  {
                     if(this.currentFrame == 81)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 90,clip.y - 70,2,-1);
                     }
                     if(this.currentFrame == 96)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 150,clip.y - 140,2,-1);
                     }
                     if(this.currentFrame == 101)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 180,clip.y - 150,2,-1);
                     }
                     if(this.currentFrame == 106)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 200,clip.y - 160,2,-1);
                     }
                     if(this.currentFrame == 117)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 160,clip.y - 130,2,-1);
                     }
                     if(this.currentFrame == 122)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 70,clip.y - 110,2,-1);
                     }
                     if(this.currentFrame == 127)
                     {
                        mGF.effectMgr.fatalEffect(clip.x - 0,clip.y - 100,2,-1);
                     }
                  }
                  else
                  {
                     if(this.currentFrame == 81)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 90,clip.y - 70,2,1);
                     }
                     if(this.currentFrame == 96)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 150,clip.y - 140,2,1);
                     }
                     if(this.currentFrame == 101)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 180,clip.y - 150,2,1);
                     }
                     if(this.currentFrame == 106)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 200,clip.y - 160,2,1);
                     }
                     if(this.currentFrame == 117)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 160,clip.y - 130,2,1);
                     }
                     if(this.currentFrame == 122)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 70,clip.y - 110,2,1);
                     }
                     if(this.currentFrame == 127)
                     {
                        mGF.effectMgr.fatalEffect(clip.x + 0,clip.y - 100,2,1);
                     }
                  }
                  mGF.soundMgr.playSoundEffect("hit_stab3",0.5);
               }
            }
            if(this.currentFrame == 79)
            {
               mGF.soundMgr.playSoundEffect("se_swing3",0.7);
            }
            if(this.currentFrame == 115)
            {
               mGF.soundMgr.playSoundEffect("se_swing3",0.7);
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

